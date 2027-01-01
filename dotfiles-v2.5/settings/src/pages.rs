//! UI for the Power & screen and Backup & restore pages.
use crate::{attach_field, backup, label, page_header, panel, power, show_message};
use gtk::prelude::*;
use gtk::{ApplicationWindow, Button, CheckButton, ComboBoxText, SpinButton};

fn note(text: &str) -> gtk::Box {
    let inner = label(text, Some("help-text"));
    inner.set_wrap(true);
    let outer = gtk::Box::new(gtk::Orientation::Vertical, 0);
    outer.add_css_class("help-box");
    outer.set_margin_top(12);
    outer.append(&inner);
    outer
}

pub fn build_power_page(parent: &ApplicationWindow) -> gtk::Box {
    let page = gtk::Box::new(gtk::Orientation::Vertical, 0);
    page.append(&page_header("Power & screen", "Choose when the screen locks and turns off. 0 means never.", "HARDWARE  /  POWER"));
    let current = power::load();
    let card = panel("Idle time (minutes)");
    let grid = gtk::Grid::new();
    grid.set_column_spacing(20);
    grid.set_row_spacing(14);
    let lock = SpinButton::with_range(0.0, 240.0, 1.0);
    let off = SpinButton::with_range(0.0, 240.0, 1.0);
    lock.set_value(f64::from(current.lock_minutes));
    off.set_value(f64::from(current.off_minutes));
    attach_field(&grid, 0, "Lock screen after", &lock);
    attach_field(&grid, 1, "Turn screen off after", &off);
    card.append(&grid);

    let awake = CheckButton::with_label("Keep awake (no lock, no blanking) until unchecked or i3 restarts");
    card.append(&awake);
    let save = Button::with_label("Save & apply");
    save.add_css_class("suggested-action");
    save.set_halign(gtk::Align::End);
    card.append(&save);
    page.append(&card);
    page.append(&note("Saved to ~/.config/i3/power.sh. Auto-lock needs xss-lock and also locks before suspend. This page does not put the computer to sleep."));

    let window = parent.clone();
    let awake_handler = awake.connect_toggled(move |check| {
        let result = if check.is_active() { power::keep_awake() } else { power::resume() };
        if let Err(error) = result {
            show_message(&window, "Could not change keep awake", &error, true);
        }
    });

    let window = parent.clone();
    save.connect_clicked(move |_| {
        lock.update();
        off.update();
        let settings = power::PowerSettings {
            lock_minutes: lock.value_as_int().max(0) as u32,
            off_minutes: off.value_as_int().max(0) as u32,
        };
        match power::save_and_apply(settings) {
            Ok(message) => {
                // Saving already applied the settings, so do not run the script twice.
                awake.block_signal(&awake_handler);
                awake.set_active(false);
                awake.unblock_signal(&awake_handler);
                show_message(&window, "Power & screen", &message, false);
            }
            Err(error) => show_message(&window, "Could not save", &error, true),
        }
    });
    page
}

fn fill(combo: &ComboBoxText) {
    combo.remove_all();
    for path in backup::list() {
        let Some(name) = path.file_name().map(|n| n.to_string_lossy().into_owned()) else { continue };
        let seconds = name.split('-').next().and_then(|s| s.parse::<i64>().ok());
        // Names made by this app start with Unix seconds; installer names are already dates.
        let shown = seconds
            .filter(|s| *s > 1_000_000_000)
            .and_then(|s| gtk::glib::DateTime::from_unix_local(s).ok())
            .and_then(|d| d.format("%d %b %Y  %H:%M:%S").ok())
            .map(|d| if name.ends_with("-before-restore") { format!("{d}  (before restore)") } else { d.to_string() })
            .unwrap_or_else(|| name.clone());
        combo.append(Some(&name), &shown);
    }
    combo.set_active(Some(0));
}

pub fn build_backup_page(parent: &ApplicationWindow) -> gtk::Box {
    let page = gtk::Box::new(gtk::Orientation::Vertical, 0);
    page.append(&page_header("Backup & restore", "Save your desktop config and bring it back when something breaks.", "SYSTEM  /  DOTFILES"));
    let card = panel("Backups in ~/.dotfiles-backup");
    let combo = ComboBoxText::new();
    fill(&combo);
    card.append(&combo);

    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let create = Button::with_label("Back up now");
    let restore = Button::with_label("Restore selected…");
    create.add_css_class("suggested-action");
    let spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    row.append(&create);
    row.append(&spacer);
    row.append(&restore);
    card.append(&row);
    page.append(&card);
    page.append(&note(&format!(
        "Included: {}. Restore first saves the current state, overwrites files with the same name and keeps newer extra files.",
        backup::FOLDERS.join(", ")
    )));

    let window = parent.clone();
    let list = combo.clone();
    create.connect_clicked(move |_| match backup::create() {
        Ok(path) => {
            fill(&list);
            show_message(&window, "Backup created", &path.display().to_string(), false);
        }
        Err(error) => show_message(&window, "Backup failed", &error, true),
    });

    let window = parent.clone();
    restore.connect_clicked(move |_| {
        let Some(name) = combo.active_id() else {
            show_message(&window, "Nothing to restore", "Create a backup first.", false);
            return;
        };
        let chosen = backup::backup_root().join(name.as_str());
        let shown = combo.active_text().map(|s| s.to_string()).unwrap_or_default();
        let dialog = gtk::AlertDialog::builder()
            .modal(true)
            .message("Restore this backup?")
            .detail(format!("{shown}\nYour current config is backed up first."))
            .buttons(["Cancel", "Restore"])
            .cancel_button(0)
            .default_button(0)
            .build();
        let window_after = window.clone();
        let list = combo.clone();
        dialog.choose(Some(&window), None::<&gtk::gio::Cancellable>, move |answer| {
            if answer != Ok(1) {
                return;
            }
            match backup::restore(&chosen) {
                Ok(safety) => {
                    fill(&list);
                    let check = std::process::Command::new("i3").arg("-C").output();
                    let advice = match check {
                        Ok(out) if out.status.success() => "Press Super+Shift+R to restart i3 and load it.",
                        _ => "i3 -C reports a problem. Check the config before restarting i3.",
                    };
                    show_message(&window_after, "Restored", &format!("{advice}\nPrevious config: {}", safety.display()), false);
                }
                Err(error) => show_message(&window_after, "Restore failed", &error, true),
            }
        });
    });
    page
}
