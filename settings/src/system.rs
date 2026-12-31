use crate::util::command_stdout;
use std::fs;

#[derive(Clone, Copy, Debug)]
pub struct CpuSample {
    pub total: u64,
    pub idle: u64,
}

#[derive(Clone, Copy, Debug)]
pub struct NetworkSample {
    pub received: u64,
    pub sent: u64,
}

pub fn read_cpu_sample() -> Option<CpuSample> {
    let text = fs::read_to_string("/proc/stat").ok()?;
    let first = text.lines().next()?;
    let values: Vec<u64> = first
        .split_whitespace()
        .skip(1)
        .filter_map(|value| value.parse().ok())
        .collect();
    if values.len() < 4 {
        return None;
    }
    // The guest and guest_nice counters are already included in user/nice.
    // Count the first eight fields only to avoid double-counting them.
    let total: u64 = values.iter().take(8).copied().sum();
    let idle = values[3].saturating_add(values.get(4).copied().unwrap_or(0));
    Some(CpuSample { total, idle })
}

pub fn cpu_percent(previous: Option<CpuSample>, current: CpuSample) -> Option<f64> {
    let previous = previous?;
    let total_delta = current.total.checked_sub(previous.total)?;
    let idle_delta = current.idle.checked_sub(previous.idle)?;
    if total_delta == 0 {
        return None;
    }
    Some(((1.0 - idle_delta as f64 / total_delta as f64) * 100.0).clamp(0.0, 100.0))
}

/// Returns total, used (total - MemAvailable), and available bytes.
pub fn read_memory() -> Option<(u64, u64, u64)> {
    let text = fs::read_to_string("/proc/meminfo").ok()?;
    let mut total_kib = None;
    let mut available_kib = None;
    for line in text.lines() {
        let (key, rest) = line.split_once(':')?;
        let number = rest.split_whitespace().next()?.parse::<u64>().ok()?;
        match key {
            "MemTotal" => total_kib = Some(number),
            "MemAvailable" => available_kib = Some(number),
            _ => {}
        }
    }
    let total = total_kib?.saturating_mul(1024);
    let available = available_kib?.saturating_mul(1024).min(total);
    Some((total, total.saturating_sub(available), available))
}

pub fn read_disk() -> Option<(u64, u64, u64)> {
    let output = command_stdout("df", &["-B1", "--output=used,size,avail", "/"]).ok()?;
    let line = output.lines().last()?;
    let values: Vec<u64> = line.split_whitespace().filter_map(|v| v.parse().ok()).collect();
    if values.len() < 3 { return None; }
    Some((values[0], values[1], values[2]))
}

pub fn read_network_sample() -> Option<NetworkSample> {
    let text = fs::read_to_string("/proc/net/dev").ok()?;
    let mut received = 0_u64;
    let mut sent = 0_u64;
    for line in text.lines().skip(2) {
        let Some((interface, data)) = line.split_once(':') else { continue };
        if interface.trim() == "lo" { continue; }
        let values: Vec<u64> = data.split_whitespace().filter_map(|v| v.parse().ok()).collect();
        if values.len() >= 9 {
            received = received.saturating_add(values[0]);
            sent = sent.saturating_add(values[8]);
        }
    }
    Some(NetworkSample { received, sent })
}

pub fn cpu_model() -> String {
    let Ok(text) = fs::read_to_string("/proc/cpuinfo") else { return "Not detected".into() };
    text.lines()
        .find_map(|line| {
            let (key, value) = line.split_once(':')?;
            if key.trim() == "model name" { Some(value.trim().to_string()) } else { None }
        })
        .unwrap_or_else(|| "Not detected".into())
}

pub fn os_name() -> String {
    let Ok(text) = fs::read_to_string("/etc/os-release") else { return "Linux".into() };
    for line in text.lines() {
        if let Some(value) = line.strip_prefix("PRETTY_NAME=") {
            return value.trim_matches('"').to_string();
        }
    }
    "Linux".into()
}

pub fn gpu_name() -> String {
    if let Ok(output) = command_stdout("lspci", &["-nn"]) {
        let entries: Vec<String> = output
            .lines()
            .filter(|line| {
                let lower = line.to_ascii_lowercase();
                lower.contains("vga compatible controller")
                    || lower.contains("3d controller")
                    || lower.contains("display controller")
            })
            .filter_map(|line| line.split_once(": ").map(|(_, name)| name.trim().to_string()))
            .collect();
        if !entries.is_empty() {
            return entries.join(" / ");
        }
    }

    let mut ids = Vec::new();
    let Ok(entries) = fs::read_dir("/sys/class/drm") else { return "Not detected (install pciutils for model name)".into() };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with("card") || name.contains('-') { continue; }
        let device = entry.path().join("device");
        let vendor = fs::read_to_string(device.join("vendor")).ok();
        let model = fs::read_to_string(device.join("device")).ok();
        if let (Some(vendor), Some(model)) = (vendor, model) {
            let id = format!("PCI {}:{}", vendor.trim(), model.trim());
            if !ids.contains(&id) { ids.push(id); }
        }
    }
    if ids.is_empty() { "Not detected".into() } else { ids.join(" / ") }
}

pub fn cpu_temperature() -> String {
    let preferred = ["coretemp", "k10temp", "zenpower", "cpu_thermal", "acpitz"];
    let mut readings = Vec::new();
    if let Ok(hwmons) = fs::read_dir("/sys/class/hwmon") {
        for hwmon in hwmons.flatten() {
            let path = hwmon.path();
            let name = fs::read_to_string(path.join("name")).unwrap_or_default();
            let normalized_name = name.trim().to_ascii_lowercase();
            if !preferred.iter().any(|candidate| normalized_name.contains(*candidate)) {
                continue;
            }
            if let Ok(sensors) = fs::read_dir(&path) {
                for sensor in sensors.flatten() {
                    let sensor_name = sensor.file_name().to_string_lossy().to_string();
                    if !sensor_name.starts_with("temp") || !sensor_name.ends_with("_input") { continue; }
                    if let Ok(raw) = fs::read_to_string(sensor.path()) {
                        if let Ok(number) = raw.trim().parse::<f64>() {
                            let celsius = if number > 1000.0 { number / 1000.0 } else { number };
                            if (0.0..130.0).contains(&celsius) { readings.push(celsius); }
                        }
                    }
                }
            }
        }
    }
    if readings.is_empty() {
        if let Ok(zones) = fs::read_dir("/sys/class/thermal") {
            for zone in zones.flatten() {
                if !zone.file_name().to_string_lossy().starts_with("thermal_zone") { continue; }
                if let Ok(raw) = fs::read_to_string(zone.path().join("temp")) {
                    if let Ok(number) = raw.trim().parse::<f64>() {
                        let celsius = if number > 1000.0 { number / 1000.0 } else { number };
                        if (0.0..130.0).contains(&celsius) { readings.push(celsius); }
                    }
                }
            }
        }
    }
    readings.into_iter().reduce(f64::max)
        .map(|value| format!("{value:.0} °C"))
        .unwrap_or_else(|| "Not exposed by hardware".into())
}

pub fn uptime() -> String {
    let Ok(text) = fs::read_to_string("/proc/uptime") else { return "Not available".into() };
    let Some(first) = text.split_whitespace().next() else { return "Not available".into() };
    let Ok(mut seconds) = first.parse::<u64>() else { return "Not available".into() };
    let days = seconds / 86_400;
    seconds %= 86_400;
    let hours = seconds / 3_600;
    seconds %= 3_600;
    let minutes = seconds / 60;
    if days > 0 { format!("{days}d {hours}h {minutes}m") }
    else if hours > 0 { format!("{hours}h {minutes}m") }
    else { format!("{minutes}m") }
}

pub fn format_bytes(value: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut amount = value as f64;
    let mut index = 0;
    while amount >= 1024.0 && index < UNITS.len() - 1 {
        amount /= 1024.0;
        index += 1;
    }
    if index == 0 { format!("{} {}", amount as u64, UNITS[index]) }
    else { format!("{amount:.1} {}", UNITS[index]) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates_cpu_percent_from_deltas() {
        let previous = CpuSample { total: 100, idle: 80 };
        let current = CpuSample { total: 200, idle: 150 };
        let actual = cpu_percent(Some(previous), current).unwrap();
        assert!(
            (actual - 30.0).abs() < 1e-9,
            "expected 30.0, got {actual}"
        );
    }

    #[test]
    fn formats_bytes() {
        assert_eq!(format_bytes(1024), "1.0 KiB");
        assert_eq!(format_bytes(1024 * 1024), "1.0 MiB");
    }
}
