use crate::util::{backup_file, timestamp, write_atomic};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone, Debug)]
pub struct Binding {
    pub kind: String,
    pub options: String,
    pub key: String,
    pub command: String,
    pub line_index: usize,
    pub indent: String,
}

pub fn find_i3_config() -> PathBuf {
    let xdg = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| crate::util::home_dir().join(".config"));
    let candidates = [xdg.join("i3/config"), crate::util::home_dir().join(".i3/config")];
    candidates
        .iter()
        .find(|p| p.is_file())
        .cloned()
        .unwrap_or_else(|| candidates[0].clone())
}

pub fn read_config(path: &Path) -> Result<String, String> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(error) => Err(format!("Could not read {}: {error}", path.display())),
    }
}

pub fn parse_bindings(text: &str) -> Vec<Binding> {
    let mut bindings = Vec::new();
    for (line_index, line) in text.split('\n').enumerate() {
        let trimmed = line.trim_start();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let indent_len = line.len() - trimmed.len();
        let indent = line[..indent_len].to_string();
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        if parts.len() < 3 || (parts[0] != "bindsym" && parts[0] != "bindcode") {
            continue;
        }
        let kind = parts[0].to_string();
        let mut key_index = 1;
        while key_index < parts.len() - 1 && parts[key_index].starts_with("--") {
            key_index += 1;
        }
        if key_index >= parts.len() - 1 {
            continue;
        }
        let options = parts[1..key_index].join(" ");
        let key = parts[key_index].to_string();
        let command = parts[key_index + 1..].join(" ");
        if command.is_empty() {
            continue;
        }
        bindings.push(Binding {
            kind,
            options,
            key,
            command,
            line_index,
            indent,
        });
    }
    bindings
}

pub fn replace_binding_full(text: &str, binding: &Binding, kind: &str, key: &str, command: &str) -> String {
    let mut lines: Vec<String> = text.split('\n').map(str::to_string).collect();
    if binding.line_index >= lines.len() {
        return text.to_string();
    }
    let options = if binding.options.is_empty() { String::new() } else { format!("{} ", binding.options) };
    lines[binding.line_index] = format!("{}{} {}{} {}", binding.indent, kind, options, key, command);
    lines.join("\n")
}

pub fn add_binding(text: &str, kind: &str, key: &str, command: &str) -> String {
    let mut result = text.to_string();
    if !result.is_empty() && !result.ends_with('\n') {
        result.push('\n');
    }
    if !result.is_empty() && !result.ends_with("\n\n") {
        result.push('\n');
    }
    result.push_str(&format!("{kind} {key} {command}\n"));
    result
}

pub fn delete_binding(text: &str, binding: &Binding) -> String {
    let mut lines: Vec<&str> = text.split('\n').collect();
    if binding.line_index < lines.len() {
        lines.remove(binding.line_index);
    }
    lines.join("\n")
}

/// Validate a candidate i3 config, back up the current file, then atomically replace it.
/// `expected_disk_text` prevents overwriting edits made by another program after loading.
pub fn save_config(path: &Path, expected_disk_text: &str, new_text: &str) -> Result<String, String> {
    if !path.is_file() {
        return Err(format!("The i3 config file does not exist at {}. Nothing was created or changed.", path.display()));
    }
    let current = read_config(path)?;
    if current != expected_disk_text {
        return Err("The i3 config changed on disk since it was loaded. Reload it in the editor before saving.".into());
    }

    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent).map_err(|e| format!("Could not create config directory: {e}"))?;
    let file_name = path.file_name().and_then(|s| s.to_str()).unwrap_or("config");
    let candidate = path.with_file_name(format!(".{file_name}.validate-{}-{}", std::process::id(), timestamp()));
    fs::write(&candidate, new_text).map_err(|e| format!("Could not create validation file: {e}"))?;

    let validation = Command::new("i3")
        .args(["-C", "-c"])
        .arg(&candidate)
        .output()
        .map_err(|e| format!("Could not run i3 config validation: {e}. Install i3-wm first."));
    let _ = fs::remove_file(&candidate);
    let validation = validation?;
    if !validation.status.success() {
        let stderr = String::from_utf8_lossy(&validation.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&validation.stdout).trim().to_string();
        let details = if !stderr.is_empty() { stderr } else { stdout };
        return Err(if details.is_empty() { "i3 rejected the configuration. No file was changed.".into() } else { format!("i3 rejected the configuration:\n{details}\n\nNo file was changed.") });
    }

    let backup = backup_file(path).map_err(|e| format!("Could not back up the current config: {e}"))?;
    write_atomic(path, new_text).map_err(|e| {
        if let Some(backup_path) = backup.as_ref() {
            format!("Could not replace the config: {e}. Backup: {}", backup_path.display())
        } else {
            format!("Could not write the config: {e}")
        }
    })?;

    let reload = Command::new("i3-msg").arg("reload").output();
    let backup_text = backup.as_ref().map(|p| format!(" Backup: {}.", p.display())).unwrap_or_default();
    match reload {
        Ok(output) if output.status.success() => Ok(format!("Configuration saved, validated, and i3 reloaded.{backup_text}")),
        Ok(output) => {
            let detail = String::from_utf8_lossy(&output.stderr).trim().to_string();
            Ok(format!("Configuration saved and validated, but i3-msg reload did not succeed. Reload i3 manually after checking the session. {}{backup_text}", detail))
        }
        Err(error) => Ok(format!("Configuration saved and validated, but i3-msg could not be started: {error}. Reload i3 manually.{backup_text}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_simple_and_option_bindings() {
        let text = "set $mod Mod4\nbindsym $mod+o exec app\n  bindsym --release $mod+Return exec terminal\n# bindsym $mod+x exec ignored\n";
        let rows = parse_bindings(text);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[1].options, "--release");
        assert_eq!(rows[1].key, "$mod+Return");
    }

    #[test]
    fn editing_keeps_i3_binding_options_and_indent() {
        let text = "  bindsym --release $mod+Return exec terminal\n";
        let binding = parse_bindings(text).remove(0);
        let updated = replace_binding_full(text, &binding, "bindsym", "$mod+T", "exec alacritty");
        assert_eq!(updated, "  bindsym --release $mod+T exec alacritty\n");
    }

    #[test]
    fn add_and_delete_binding_round_trip() {
        let original = "set $mod Mod4\n";
        let added = add_binding(original, "bindsym", "$mod+o", "exec settings");
        assert_eq!(parse_bindings(&added).len(), 1);
        let parsed = parse_bindings(&added);
        let removed = delete_binding(&added, &parsed[0]);
        assert!(parse_bindings(&removed).is_empty());
    }
}
