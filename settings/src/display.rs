use crate::util::{backup_file, command_stdout, write_atomic, xdg_config_home};

#[derive(Clone, Debug)]
pub struct Mode {
    pub name: String,
    pub rates: Vec<String>,
    pub current_rate: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Monitor {
    pub name: String,
    pub modes: Vec<Mode>,
    pub current_mode: Option<String>,
}

pub fn parse_xrandr(text: &str) -> Vec<Monitor> {
    let mut monitors: Vec<Monitor> = Vec::new();
    let mut current: Option<usize> = None;

    for line in text.lines() {
        let trimmed = line.trim();
        let words: Vec<&str> = trimmed.split_whitespace().collect();
        if words.len() >= 2 && (words[1] == "connected" || words[1] == "disconnected") {
            current = None;
            if words[1] == "connected" {
                let current_mode = words.iter().find_map(|word| {
                    let candidate = word.split('+').next().unwrap_or("");
                    let (w, h) = candidate.split_once('x')?;
                    if w.chars().all(|c| c.is_ascii_digit()) && h.chars().all(|c| c.is_ascii_digit()) {
                        Some(candidate.to_string())
                    } else {
                        None
                    }
                });
                monitors.push(Monitor {
                    name: words[0].to_string(),
                    modes: Vec::new(),
                    current_mode,
                });
                current = Some(monitors.len() - 1);
            }
            continue;
        }

        let Some(index) = current else { continue };
        if !line.chars().next().is_some_and(char::is_whitespace) || words.len() < 2 {
            continue;
        }
        let mode_name = words[0];
        let Some((width, height)) = mode_name.split_once('x') else { continue };
        if !width.chars().all(|c| c.is_ascii_digit()) || !height.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }

        let mut rates = Vec::new();
        let mut current_rate = None;
        for token in words.iter().skip(1) {
            let number = token.trim_end_matches(|c| c == '*' || c == '+');
            if number.parse::<f64>().is_ok() {
                let rate = format_rate(number);
                if token.contains('*') {
                    current_rate = Some(rate.clone());
                }
                rates.push(rate);
            }
        }
        if !rates.is_empty() {
            if current_rate.is_some() {
                monitors[index].current_mode = Some(mode_name.to_string());
            }
            monitors[index].modes.push(Mode {
                name: mode_name.to_string(),
                rates,
                current_rate,
            });
        }
    }
    monitors
}

fn format_rate(value: &str) -> String {
    value.to_string()
}

pub fn query_monitors() -> Result<Vec<Monitor>, String> {
    let output = command_stdout("xrandr", &["--query"])?;
    Ok(parse_xrandr(&output))
}

pub fn apply_mode(output: &str, mode: &str, rate: Option<&str>) -> Result<(), String> {
    // These arguments come from xrandr's own output and are passed without a shell.
    let mut args = vec!["--output", output, "--mode", mode];
    if let Some(rate) = rate {
        args.extend(["--rate", rate]);
    }
    let result = std::process::Command::new("xrandr")
        .args(args)
        .output()
        .map_err(|e| format!("Could not start xrandr: {e}"))?;
    if result.status.success() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&result.stderr).trim().to_string();
        Err(if stderr.is_empty() { format!("xrandr exited with {}", result.status) } else { stderr })
    }
}

/// Replaces the saved line for one output and keeps the others.
pub fn updated_choices(old: &str, output: &str, mode: &str, rate: &str) -> String {
    let mut lines: Vec<String> = old
        .lines()
        .filter(|line| line.split_whitespace().next().is_some_and(|name| name != output))
        .map(str::to_string)
        .collect();
    lines.push(format!("{output} {mode} {rate}"));
    lines.join("\n") + "\n"
}

/// Saved choices are read by ~/.config/i3/monitor.sh on every i3 start.
pub fn save_choice(output: &str, mode: &str, rate: &str) -> Result<(), String> {
    let path = xdg_config_home().join("i3/monitors.conf");
    let old = std::fs::read_to_string(&path).unwrap_or_default();
    backup_file(&path).map_err(|e| format!("Could not back up {}: {e}", path.display()))?;
    write_atomic(&path, &updated_choices(&old, output, mode, rate))
        .map_err(|e| format!("Could not write {}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saving_replaces_only_the_same_output() {
        let old = "DP-1 1920x1080 60.00\nHDMI-1 1280x720 75.00\n";
        assert_eq!(
            updated_choices(old, "DP-1", "2560x1440", "165.00"),
            "HDMI-1 1280x720 75.00\nDP-1 2560x1440 165.00\n"
        );
    }

    #[test]
    fn parses_connected_monitor_modes_and_current_rate() {
        let sample = "Screen 0: minimum 8 x 8, current 1920 x 1080, maximum 32767 x 32767\neDP-1 connected primary 1920x1080+0+0 (normal left inverted right x axis y axis) 309mm x 174mm\n   1920x1080     60.05*+  59.93\n   1280x720      60.00\nHDMI-1 disconnected (normal left inverted right x axis y axis)\n";
        let parsed = parse_xrandr(sample);
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].name, "eDP-1");
        assert_eq!(parsed[0].current_mode.as_deref(), Some("1920x1080"));
        assert_eq!(parsed[0].modes[0].current_rate.as_deref(), Some("60.05"));
        assert_eq!(parsed[0].modes.len(), 2);
    }
}
