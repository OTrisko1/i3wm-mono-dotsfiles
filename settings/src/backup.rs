//! Backup and restore of the desktop config folders. Same layout as the dotfiles installer.
use crate::util::{home_dir, timestamp, xdg_config_home};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub const FOLDERS: [&str; 8] = ["i3", "polybar", "alacritty", "rofi", "picom", "dunst", "fastfetch", "gtk-3.0"];

pub fn backup_root() -> PathBuf {
    home_dir().join(".dotfiles-backup")
}

/// Copies regular files, following symlinks. Sockets and broken links are skipped.
fn copy_tree(from: &Path, to: &Path, depth: u8) -> io::Result<usize> {
    if depth > 8 {
        return Err(io::Error::other(format!("Folder nesting is too deep at {}", from.display())));
    }
    let mut count = 0;
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let source = entry?.path();
        let Some(name) = source.file_name() else { continue };
        let target = to.join(name);
        if source.is_dir() {
            count += copy_tree(&source, &target, depth + 1)?;
        } else if source.is_file() {
            fs::copy(&source, &target)?;
            count += 1;
        }
    }
    Ok(count)
}

fn create_in(config: &Path, root: &Path, label: &str) -> Result<PathBuf, String> {
    let destination = root.join(format!("{}{label}", timestamp()));
    let mut count = 0;
    for folder in FOLDERS {
        let source = config.join(folder);
        if source.is_dir() {
            count += copy_tree(&source, &destination.join(folder), 0)
                .map_err(|e| format!("Backup of {folder} failed: {e}"))?;
        }
    }
    if count == 0 {
        return Err("There are no config files to back up.".into());
    }
    Ok(destination)
}

fn list_in(root: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = fs::read_dir(root)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| FOLDERS.iter().any(|f| p.join(f).is_dir()))
        .collect();
    found.sort_by_key(|p| std::cmp::Reverse(fs::metadata(p).and_then(|m| m.modified()).ok()));
    found
}

/// Overlays the backup on the current config, after saving the current state.
/// Files that only exist now are kept.
fn restore_in(backup: &Path, config: &Path, root: &Path) -> Result<PathBuf, String> {
    if !FOLDERS.iter().any(|f| backup.join(f).is_dir()) {
        return Err("This backup has no config folders.".into());
    }
    let safety = create_in(config, root, "-before-restore")?;
    for folder in FOLDERS {
        let source = backup.join(folder);
        if source.is_dir() {
            copy_tree(&source, &config.join(folder), 0).map_err(|e| {
                format!("Restoring {folder} failed: {e}\nYour previous config is saved in {}", safety.display())
            })?;
        }
    }
    Ok(safety)
}

pub fn create() -> Result<PathBuf, String> {
    create_in(&xdg_config_home(), &backup_root(), "")
}

pub fn list() -> Vec<PathBuf> {
    list_in(&backup_root())
}

pub fn restore(backup: &Path) -> Result<PathBuf, String> {
    restore_in(backup, &xdg_config_home(), &backup_root())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restore_brings_back_files_and_saves_current_state() {
        let base = std::env::temp_dir().join(format!("ms-backup-test-{}", timestamp()));
        let (config, root) = (base.join("config"), base.join("backups"));
        fs::create_dir_all(config.join("i3/themes")).unwrap();
        fs::write(config.join("i3/config"), "old").unwrap();
        fs::write(config.join("i3/themes/a"), "theme").unwrap();

        let backup = create_in(&config, &root, "").unwrap();
        fs::write(config.join("i3/config"), "new").unwrap();
        fs::write(config.join("i3/extra"), "keep").unwrap();

        let safety = restore_in(&backup, &config, &root).unwrap();
        assert_eq!(fs::read_to_string(config.join("i3/config")).unwrap(), "old");
        assert_eq!(fs::read_to_string(config.join("i3/themes/a")).unwrap(), "theme");
        assert_eq!(fs::read_to_string(config.join("i3/extra")).unwrap(), "keep");
        assert_eq!(fs::read_to_string(safety.join("i3/config")).unwrap(), "new");
        assert_eq!(list_in(&root).len(), 2);
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn refuses_empty_backup() {
        let base = std::env::temp_dir().join(format!("ms-empty-test-{}", timestamp()));
        fs::create_dir_all(&base).unwrap();
        assert!(create_in(&base.join("config"), &base.join("backups"), "").is_err());
        assert!(restore_in(&base, &base.join("config"), &base.join("backups")).is_err());
        fs::remove_dir_all(base).unwrap();
    }
}
