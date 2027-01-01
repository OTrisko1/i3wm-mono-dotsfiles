//! Screen blanking and auto-lock, stored in a small script that i3 runs on start.
use crate::util::{backup_file, write_atomic, xdg_config_home};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PowerSettings {
    /// Idle minutes before i3lock starts. 0 means never.
    pub lock_minutes: u32,
    /// Idle minutes before the monitor powers off. 0 means never.
    pub off_minutes: u32,
}

impl Default for PowerSettings {
    fn default() -> Self {
        Self { lock_minutes: 0, off_minutes: 10 }
    }
}

pub fn script_path() -> PathBuf {
    xdg_config_home().join("i3/power.sh")
}

pub fn parse(text: &str) -> PowerSettings {
    let value = |key: &str| {
        text.lines()
            .find_map(|line| line.strip_prefix(key))
            .and_then(|v| v.trim().parse::<u32>().ok())
    };
    let default = PowerSettings::default();
    PowerSettings {
        lock_minutes: value("# lock_minutes=").unwrap_or(default.lock_minutes),
        off_minutes: value("# screen_off_minutes=").unwrap_or(default.off_minutes),
    }
}

pub fn render(settings: PowerSettings) -> String {
    let lock = settings.lock_minutes.saturating_mul(60);
    let off = settings.off_minutes.saturating_mul(60);
    let mut script = format!(
        "#!/usr/bin/env bash\n# Managed by Minimal Settings (Power & screen)\n# lock_minutes={}\n# screen_off_minutes={}\n\npkill -u \"$UID\" -x xss-lock\n",
        settings.lock_minutes, settings.off_minutes
    );
    if off == 0 {
        script.push_str("xset -dpms\n");
    } else {
        script.push_str(&format!("xset +dpms\nxset dpms 0 0 {off}\n"));
    }
    if lock == 0 {
        script.push_str("xset s off\n");
    } else {
        script.push_str(&format!(
            "xset s {lock} {lock}\nxset s noblank\nexec xss-lock -- i3lock -n -c 101010\n"
        ));
    }
    script
}

pub fn load() -> PowerSettings {
    fs::read_to_string(script_path()).map(|t| parse(&t)).unwrap_or_default()
}

fn run_script(path: &Path) -> Result<(), String> {
    // The script may end in a long-running xss-lock, so do not wait for it here.
    let mut child = Command::new("bash")
        .arg(path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Could not run {}: {e}", path.display()))?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

fn require(program: &str) -> Result<(), String> {
    let found = std::env::var_os("PATH")
        .is_some_and(|paths| std::env::split_paths(&paths).any(|dir| dir.join(program).is_file()));
    if found { Ok(()) } else { Err(format!("`{program}` is not installed.")) }
}

/// Saves the script (with a backup of the previous one) and applies it now.
pub fn save_and_apply(settings: PowerSettings) -> Result<String, String> {
    require("xset")?;
    if settings.lock_minutes > 0 {
        require("xss-lock")?;
        require("i3lock")?;
    }
    let path = script_path();
    backup_file(&path).map_err(|e| format!("Could not back up {}: {e}", path.display()))?;
    write_atomic(&path, &render(settings)).map_err(|e| format!("Could not write {}: {e}", path.display()))?;
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755))
        .map_err(|e| format!("Could not make the script executable: {e}"))?;
    run_script(&path)?;

    let i3 = fs::read_to_string(xdg_config_home().join("i3/config")).unwrap_or_default();
    let linked = i3.lines().any(|l| {
        let l = l.trim_start();
        l.starts_with("exec") && l.contains("i3/power.sh")
    });
    Ok(if linked {
        "Saved and applied. i3 will apply it again on start.".into()
    } else {
        "Applied now. To keep it after reboot, add this line to your i3 config:\nexec_always --no-startup-id ~/.config/i3/power.sh".into()
    })
}

/// Temporary: stops blanking and locking until `resume` or the next i3 restart.
pub fn keep_awake() -> Result<(), String> {
    require("xset")?;
    // No xss-lock process is fine, so its exit status is ignored.
    let _ = Command::new("pkill").args(["-x", "xss-lock"]).status();
    for args in [["s", "off"].as_slice(), &["-dpms"]] {
        let status = Command::new("xset").args(args).status().map_err(|e| e.to_string())?;
        if !status.success() {
            return Err("xset failed. Is an X11 session running?".into());
        }
    }
    Ok(())
}

pub fn resume() -> Result<(), String> {
    let path = script_path();
    if path.is_file() {
        run_script(&path)
    } else {
        save_and_apply(PowerSettings::default()).map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_and_parse_round_trip() {
        for (lock_minutes, off_minutes) in [(0, 0), (5, 10), (0, 15), (30, 0)] {
            let settings = PowerSettings { lock_minutes, off_minutes };
            assert_eq!(parse(&render(settings)), settings);
        }
    }

    #[test]
    fn locker_only_starts_when_enabled() {
        assert!(!render(PowerSettings { lock_minutes: 0, off_minutes: 10 }).contains("exec xss-lock"));
        let script = render(PowerSettings { lock_minutes: 5, off_minutes: 0 });
        assert!(script.contains("xset s 300 300"));
        assert!(script.contains("xset -dpms"));
    }
}
