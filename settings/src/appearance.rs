use crate::util::{backup_file, command_stdout, home_dir, latest_backup, write_atomic, xdg_config_home};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

pub const APPEARANCE_KEYS: [&str; 5] = [
    "gtk-theme-name",
    "gtk-icon-theme-name",
    "gtk-cursor-theme-name",
    "gtk-font-name",
    "gtk-application-prefer-dark-theme",
];

pub fn settings_path() -> PathBuf {
    xdg_config_home().join("gtk-3.0/settings.ini")
}

pub fn read_settings(path: &Path) -> Result<(String, BTreeMap<String, String>), String> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(format!("Could not read {}: {error}", path.display())),
    };
    let mut values = BTreeMap::new();
    let mut in_settings = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            in_settings = trimmed[1..trimmed.len() - 1].eq_ignore_ascii_case("Settings");
            continue;
        }
        if !in_settings || trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with(';') {
            continue;
        }
        if let Some((key, value)) = trimmed.split_once('=') {
            let key = key.trim();
            if APPEARANCE_KEYS.contains(&key) {
                values.insert(key.to_string(), value.trim().to_string());
            }
        }
    }
    Ok((text, values))
}

pub fn update_settings_text(original: &str, updates: &BTreeMap<String, Option<String>>) -> String {
    let mut lines: Vec<String> = original.lines().map(str::to_string).collect();
    if original.is_empty() {
        lines.clear();
    }

    let mut section_start = None;
    let mut section_end = lines.len();
    for index in 0..lines.len() {
        let trimmed = lines[index].trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            if section_start.is_some() {
                section_end = index;
                break;
            }
            if trimmed[1..trimmed.len() - 1].eq_ignore_ascii_case("Settings") {
                section_start = Some(index);
            }
        }
    }

    if section_start.is_none() {
        if !lines.is_empty() && !lines.last().is_some_and(|line| line.trim().is_empty()) {
            lines.push(String::new());
        }
        lines.push("[Settings]".to_string());
        section_start = Some(lines.len() - 1);
        section_end = lines.len();
    }

    let start = section_start.unwrap_or(0);
    let mut seen = BTreeSet::new();
    let mut replacement = Vec::new();
    for line in lines[start + 1..section_end].iter() {
        let trimmed = line.trim();
        let Some((key, _)) = trimmed.split_once('=') else {
            replacement.push(line.clone());
            continue;
        };
        let key = key.trim();
        if let Some(value) = updates.get(key) {
            if !seen.insert(key.to_string()) {
                continue;
            }
            if let Some(value) = value {
                replacement.push(format!("{key}={value}"));
            }
        } else {
            replacement.push(line.clone());
        }
    }
    for (key, value) in updates {
        if !seen.contains(key) {
            if let Some(value) = value {
                replacement.push(format!("{key}={value}"));
            }
        }
    }

    let mut result = Vec::new();
    result.extend(lines[..=start].iter().cloned());
    result.extend(replacement);
    if section_end < lines.len() {
        result.extend(lines[section_end..].iter().cloned());
    }
    let mut output = result.join("\n");
    output.push('\n');
    output
}

pub fn list_installed_themes(kind: &str) -> Vec<String> {
    let home = home_dir();
    let roots: Vec<PathBuf> = if kind == "gtk" {
        vec![
            home.join(".themes"),
            home.join(".local/share/themes"),
            PathBuf::from("/usr/local/share/themes"),
            PathBuf::from("/usr/share/themes"),
        ]
    } else {
        vec![
            home.join(".icons"),
            home.join(".local/share/icons"),
            PathBuf::from("/usr/local/share/icons"),
            PathBuf::from("/usr/share/icons"),
        ]
    };

    let mut names = BTreeSet::new();
    for root in roots {
        let Ok(entries) = fs::read_dir(root) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let Some(name) = path.file_name().and_then(|s| s.to_str()) else { continue };
            if name.starts_with('.') {
                continue;
            }
            let valid = match kind {
                "gtk" => path.join("gtk-3.0/gtk.css").is_file(),
                "cursor" => path.join("cursors").is_dir(),
                _ => path.join("index.theme").is_file(),
            };
            if valid {
                names.insert(name.to_string());
            }
        }
    }
    names.into_iter().collect()
}

pub fn list_fonts() -> Vec<String> {
    let fallback = vec!["Sans".to_string(), "Serif".to_string(), "Monospace".to_string()];
    let Ok(output) = command_stdout("fc-list", &["--format=%{family}\\n"]) else { return fallback };
    let mut names = BTreeSet::new();
    for line in output.lines() {
        if let Some(family) = line.split(',').next() {
            let family = family.trim();
            if !family.is_empty() {
                names.insert(family.to_string());
            }
        }
    }
    if names.is_empty() { fallback } else { names.into_iter().collect() }
}

pub fn save_settings(path: &Path, expected_text: &str, updates: &BTreeMap<String, Option<String>>) -> Result<Option<PathBuf>, String> {
    let (current_text, _) = read_settings(path)?;
    if current_text != expected_text {
        return Err("GTK settings changed on disk since this page was loaded. Reload Appearance before applying.".into());
    }
    let updated = update_settings_text(&current_text, updates);
    let backup = backup_file(path).map_err(|e| format!("Could not back up GTK settings: {e}"))?;
    write_atomic(path, &updated).map_err(|e| format!("Could not write GTK settings: {e}"))?;
    Ok(backup)
}

pub fn restore_previous(path: &Path) -> Result<PathBuf, String> {
    let backup = latest_backup(path).ok_or_else(|| "No previous GTK settings backup was found.".to_string())?;
    let contents = fs::read_to_string(&backup).map_err(|e| format!("Could not read backup: {e}"))?;
    let _current_backup = backup_file(path).map_err(|e| format!("Could not back up current settings: {e}"))?;
    write_atomic(path, &contents).map_err(|e| format!("Could not restore GTK settings: {e}"))?;
    Ok(backup)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn update_preserves_unrelated_sections_and_keys() {
        let input = "[Settings]\ngtk-theme-name=Old\nother=value\n\n[Other]\na=b\n";
        let mut update = BTreeMap::new();
        update.insert("gtk-theme-name".to_string(), Some("New".to_string()));
        update.insert("gtk-icon-theme-name".to_string(), Some("Papirus".to_string()));
        let output = update_settings_text(input, &update);
        assert!(output.contains("gtk-theme-name=New"));
        assert!(output.contains("other=value"));
        assert!(output.contains("[Other]\na=b"));
    }

    #[test]
    fn update_removes_defaulted_key() {
        let input = "[Settings]\ngtk-theme-name=Old\n";
        let mut update = BTreeMap::new();
        update.insert("gtk-theme-name".to_string(), None);
        let output = update_settings_text(input, &update);
        assert!(!output.contains("gtk-theme-name="));
    }
}
