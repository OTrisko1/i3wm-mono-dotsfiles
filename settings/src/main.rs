// ComboBoxText is deprecated since GTK 4.10 but still works.
#![allow(deprecated)]

mod appearance;
mod backup;
mod display;
mod keyboard;
mod pages;
mod power;
mod system;
mod util;

use gtk::gdk;
use gtk::glib;
use gtk::prelude::*;
use gtk::{Application, ApplicationWindow, Button, ComboBoxText, Label, ListBox, ProgressBar, Stack};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::time::Instant;
use std::sync::OnceLock;

const APP_ID: &str = "io.github.minimal-settings.i3";
const CSS: &str = r#"
* { font-family: 'Inter', 'Cantarell', 'Noto Sans', sans-serif; font-size: 10pt; }
window, .root { background-color: #181818; color: #dedede; }
.sidebar { background-color: #141414; border-right: 1px solid #303030; padding: 18px 12px; }
.brand { color: #eeeeee; font-size: 13pt; font-weight: 600; }
.eyebrow { color: #777777; font-size: 8pt; font-weight: 600; letter-spacing: 0.6px; }
.muted { color: #999999; }
.page-title { color: #eeeeee; font-size: 19pt; font-weight: 600; }
.page-description { color: #999999; font-size: 9.5pt; }
.nav-button { background-color: transparent; color: #aaaaaa; border: 1px solid transparent; border-radius: 2px; padding: 8px 10px; box-shadow: none; }
.nav-button:hover { background-color: #222222; color: #eeeeee; }
.nav-button.selected { background-color: #272727; color: #f0f0f0; border: 1px solid #383838; border-left: 2px solid #dddddd; }
button { background-color: #252525; background-image: none; color: #dddddd; border: 1px solid #404040; border-radius: 2px; padding: 6px 10px; font-weight: 500; box-shadow: none; }
button:hover { background-color: #303030; border-color: #585858; }
button:active { background-color: #1c1c1c; }
button.suggested-action { background-color: #dedede; color: #111111; border: 1px solid #dedede; }
button.suggested-action:hover { background-color: #ffffff; border-color: #ffffff; }
entry, combobox, spinbutton, textview { background-color: #1e1e1e; background-image: none; color: #eeeeee; border: 1px solid #404040; border-radius: 2px; padding: 5px 7px; box-shadow: none; }
checkbutton { color: #cccccc; }
checkbutton check { background-color: #1e1e1e; border: 1px solid #555555; border-radius: 2px; }
checkbutton:checked check { background-color: #dddddd; color: #111111; border-color: #dddddd; }
.panel { background-color: transparent; border-top: 1px solid #383838; border-bottom: 1px solid #383838; border-radius: 0; padding: 12px 0; }
.metric-panel { background-color: #1f1f1f; border: 1px solid #363636; border-radius: 2px; padding: 12px; }
.section-title { color: #aaaaaa; font-size: 8pt; font-weight: 600; letter-spacing: 0.5px; }
.metric-value { color: #f0f0f0; font-size: 18pt; font-weight: 600; }
.metric-detail { color: #929292; font-size: 9pt; }
.help-box { background-color: transparent; border: 0; border-left: 2px solid #4a4a4a; border-radius: 0; padding: 7px 11px; }
.help-text { color: #888888; font-size: 9pt; }
.status { color: #cccccc; background-color: #222222; border: 1px solid #444444; border-radius: 2px; padding: 3px 7px; font-size: 8pt; font-weight: 500; }
.list-row { background-color: transparent; border-bottom: 1px solid #333333; padding: 7px 8px; }
.list-row:hover { background-color: #222222; }
listbox.panel-list { background-color: transparent; }
listbox.panel-list row { background-color: transparent; }
listbox.panel-list row:hover { background-color: #222222; }
progressbar trough { background-color: #363636; border: 0; border-radius: 0; min-height: 4px; }
progressbar progress { background-color: #c5c5c5; border: 0; border-radius: 0; min-height: 4px; }
separator { background-color: #333333; min-height: 1px; }
.warning { color: #bdbdbd; }
scrollbar trough { background-color: #181818; }
scrollbar slider { background-color: #515151; border-radius: 0; min-width: 6px; min-height: 6px; }
tooltip { background-color: #252525; color: #eeeeee; border: 1px solid #444444; }
"#;

fn install_css() {
    let provider = gtk::CssProvider::new();
    provider.load_from_data(CSS);
    if let Some(display) = gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}

fn label(text: &str, class: Option<&str>) -> Label {
    let widget = Label::new(Some(text));
    widget.set_xalign(0.0);
    if let Some(class) = class { widget.add_css_class(class); }
    widget
}

fn show_message(parent: &ApplicationWindow, title: &str, body: &str, is_error: bool) {
    let dialog = gtk::Window::builder()
        .title(title)
        .transient_for(parent)
        .modal(true)
        .default_width(440)
        .resizable(false)
        .build();
    let content = gtk::Box::new(gtk::Orientation::Vertical, 14);
    content.set_margin_top(18);
    content.set_margin_bottom(18);
    content.set_margin_start(20);
    content.set_margin_end(20);
    let title_label = label(title, Some("page-title"));
    let body_label = label(body, Some("page-description"));
    body_label.set_wrap(true);
    let close = Button::with_label("Close");
    close.set_halign(gtk::Align::End);
    let dialog_clone = dialog.clone();
    close.connect_clicked(move |_| dialog_clone.close());
    content.append(&title_label);
    content.append(&body_label);
    content.append(&close);
    dialog.set_child(Some(&content));
    if is_error { dialog.add_css_class("error-dialog"); }
    dialog.present();
}

fn page_header(title: &str, description: &str, section: &str) -> gtk::Box {
    let header = gtk::Box::new(gtk::Orientation::Vertical, 5);
    header.set_margin_bottom(20);
    header.append(&label(section, Some("eyebrow")));
    header.append(&label(title, Some("page-title")));
    let desc = label(description, Some("page-description"));
    desc.set_wrap(true);
    header.append(&desc);
    header
}

fn panel(title: &str) -> gtk::Box {
    let card = gtk::Box::new(gtk::Orientation::Vertical, 12);
    card.add_css_class("panel");
    card.append(&label(title, Some("section-title")));
    card
}

fn attach_field(grid: &gtk::Grid, row: i32, title: &str, widget: &impl IsA<gtk::Widget>) {
    let name = label(title, Some("muted"));
    name.set_valign(gtk::Align::Center);
    grid.attach(&name, 0, row, 1, 1);
    widget.set_hexpand(true);
    grid.attach(widget, 1, row, 1, 1);
}

fn build_display_page(parent: &ApplicationWindow) -> gtk::Box {
    let page = gtk::Box::new(gtk::Orientation::Vertical, 0);
    page.append(&page_header(
        "Display",
        "Select a connected monitor, resolution and refresh rate. Kept settings are restored when i3 starts.",
        "HARDWARE  /  DISPLAY",
    ));

    let card = panel("Monitor configuration");
    card.set_halign(gtk::Align::Fill);
    card.set_hexpand(true);
    let grid = gtk::Grid::new();
    grid.set_column_spacing(20);
    grid.set_row_spacing(14);

    let monitor_combo = ComboBoxText::new();
    let mode_combo = ComboBoxText::new();
    let rate_combo = ComboBoxText::new();
    monitor_combo.set_hexpand(true);
    mode_combo.set_hexpand(true);
    rate_combo.set_hexpand(true);
    attach_field(&grid, 0, "Monitor", &monitor_combo);
    attach_field(&grid, 1, "Resolution", &mode_combo);
    attach_field(&grid, 2, "Refresh rate", &rate_combo);
    card.append(&grid);

    let action_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let refresh = Button::with_label("Refresh monitors");
    let apply = Button::with_label("Apply changes");
    apply.add_css_class("suggested-action");
    action_row.append(&refresh);
    let spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    action_row.append(&spacer);
    action_row.append(&apply);
    card.append(&action_row);

    let note = label("Kept settings are saved to ~/.config/i3/monitors.conf.", Some("help-text"));
    note.set_wrap(true);
    let note_box = gtk::Box::new(gtk::Orientation::Vertical, 0);
    note_box.add_css_class("help-box");
    note_box.set_margin_top(12);
    note_box.append(&note);

    page.append(&card);
    page.append(&note_box);

    let monitors: Rc<RefCell<Vec<display::Monitor>>> = Rc::new(RefCell::new(Vec::new()));
    let mode_monitors = monitors.clone();
    let mode_combo_for_monitor = mode_combo.clone();
    let rate_combo_for_monitor = rate_combo.clone();
    monitor_combo.connect_changed(move |combo| {
        mode_combo_for_monitor.remove_all();
        rate_combo_for_monitor.remove_all();
        let Some(selected) = combo.active_text() else { return };
        let items = mode_monitors.borrow();
        let Some(monitor) = items.iter().find(|m| m.name == selected.as_str()) else { return };
        for mode in &monitor.modes { mode_combo_for_monitor.append_text(&mode.name); }
        if let Some(current) = monitor.current_mode.as_deref() {
            let index = monitor.modes.iter().position(|m| m.name == current).unwrap_or(0);
            if !monitor.modes.is_empty() { mode_combo_for_monitor.set_active(Some(index as u32)); }
        } else if !monitor.modes.is_empty() {
            mode_combo_for_monitor.set_active(Some(0));
        }
    });

    let rate_monitors = monitors.clone();
    let monitor_for_rate = monitor_combo.clone();
    let rate_combo_for_mode = rate_combo.clone();
    mode_combo.connect_changed(move |combo| {
        rate_combo_for_mode.remove_all();
        let (Some(monitor_name), Some(mode_name)) = (monitor_for_rate.active_text(), combo.active_text()) else { return };
        let items = rate_monitors.borrow();
        let Some(monitor) = items.iter().find(|m| m.name == monitor_name.as_str()) else { return };
        let Some(mode) = monitor.modes.iter().find(|m| m.name == mode_name.as_str()) else { return };
        for rate in &mode.rates { rate_combo_for_mode.append_text(&format!("{rate} Hz")); }
        let selected = mode.current_rate.as_deref().and_then(|r| mode.rates.iter().position(|x| x == r)).unwrap_or(0);
        if !mode.rates.is_empty() { rate_combo_for_mode.set_active(Some(selected as u32)); }
    });

    let refresh_data = monitors.clone();
    let monitor_select = monitor_combo.clone();
    let parent_for_refresh = parent.clone();
    let refresh_action: Rc<dyn Fn()> = Rc::new(move || {
        match display::query_monitors() {
            Ok(found) => {
                *refresh_data.borrow_mut() = found;
                monitor_select.remove_all();
                for monitor in refresh_data.borrow().iter() { monitor_select.append_text(&monitor.name); }
                if !refresh_data.borrow().is_empty() {
                    let current = refresh_data.borrow().iter().position(|m| m.current_mode.is_some()).unwrap_or(0);
                    monitor_select.set_active(Some(current as u32));
                } else {
                    show_message(&parent_for_refresh, "No connected monitors", "xrandr did not report a connected display output.", false);
                }
            }
            Err(error) => show_message(&parent_for_refresh, "Could not read display information", &error, true),
        }
    });
    let refresh_callback = refresh_action.clone();
    refresh.connect_clicked(move |_| refresh_callback());

    let monitor_for_apply = monitor_combo.clone();
    let mode_for_apply = mode_combo.clone();
    let rate_for_apply = rate_combo.clone();
    let parent_for_apply = parent.clone();
    let refresh_for_apply = refresh_action.clone();
    apply.connect_clicked(move |_| {
        let (Some(output), Some(mode)) = (monitor_for_apply.active_text(), mode_for_apply.active_text()) else {
            show_message(&parent_for_apply, "Select a display mode", "Choose a connected monitor and resolution first.", false);
            return;
        };
        let rate_text = rate_for_apply.active_text().map(|s| s.to_string());
        let rate = rate_text.as_deref().map(|s| s.trim_end_matches(" Hz"));
        // Remember the working mode so it can be restored.
        let previous = display::query_monitors().ok().and_then(|list| {
            let monitor = list.into_iter().find(|m| m.name == output.as_str())?;
            let mode = monitor.modes.into_iter().find(|m| m.current_rate.is_some())?;
            Some((mode.name, mode.current_rate))
        });
        if let Err(error) = display::apply_mode(output.as_str(), mode.as_str(), rate) {
            show_message(&parent_for_apply, "Could not apply display mode", &error, true);
            return;
        }
        let dialog = gtk::AlertDialog::builder()
            .modal(true)
            .message("Keep this display setting?")
            .detail("It reverts in 15 seconds unless you keep it.")
            .buttons(["Revert", "Keep"])
            .cancel_button(0)
            .default_button(0)
            .build();
        let cancel = gtk::gio::Cancellable::new();
        let timeout_cancel = cancel.clone();
        gtk::glib::timeout_add_seconds_local_once(15, move || timeout_cancel.cancel());
        let window = parent_for_apply.clone();
        let (output, mode) = (output.to_string(), mode.to_string());
        let rate = rate.map(str::to_string);
        let refresh_after = refresh_for_apply.clone();
        dialog.choose(Some(&parent_for_apply), Some(&cancel), move |answer| {
            if answer == Ok(1) {
                if let Some(rate) = rate.as_deref() {
                    if let Err(error) = display::save_choice(&output, &mode, rate) {
                        show_message(&window, "Applied but not saved", &error, true);
                    }
                }
            } else if let Some((old_mode, old_rate)) = &previous {
                if let Err(error) = display::apply_mode(&output, old_mode, old_rate.as_deref()) {
                    show_message(&window, "Could not revert", &error, true);
                }
            }
            refresh_after();
        });
    });

    refresh_action();
    page
}

fn build_binding_editor<F>(parent: &ApplicationWindow, title: &str, existing: Option<keyboard::Binding>, on_save: F)
where
    F: Fn(String, String, String) + 'static,
{
    let dialog = gtk::Window::builder()
        .title(title)
        .transient_for(parent)
        .modal(true)
        .default_width(480)
        .resizable(false)
        .build();
    let content = gtk::Box::new(gtk::Orientation::Vertical, 12);
    content.set_margin_top(18);
    content.set_margin_bottom(18);
    content.set_margin_start(18);
    content.set_margin_end(18);

    let kind = ComboBoxText::new();
    kind.append(Some("bindsym"), "bindsym (key symbol)");
    kind.append(Some("bindcode"), "bindcode (key code)");
    let key = gtk::Entry::new();
    key.set_placeholder_text(Some("Example: $mod+o"));
    let command = gtk::Entry::new();
    command.set_placeholder_text(Some("Example: exec --no-startup-id my-app"));
    if let Some(binding) = existing.as_ref() {
        kind.set_active_id(Some(&binding.kind));
        key.set_text(&binding.key);
        command.set_text(&binding.command);
    } else {
        kind.set_active_id(Some("bindsym"));
    }
    let grid = gtk::Grid::new();
    grid.set_column_spacing(12);
    grid.set_row_spacing(10);
    attach_field(&grid, 0, "Type", &kind);
    attach_field(&grid, 1, "Key", &key);
    attach_field(&grid, 2, "Command", &command);

    let hint = label("Use an i3 command, not a shell script pasted into this field. The full config is validated before writing.", Some("help-text"));
    hint.set_wrap(true);
    let actions = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let cancel = Button::with_label("Cancel");
    let save = Button::with_label("Save binding");
    save.add_css_class("suggested-action");
    let spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    actions.append(&spacer);
    actions.append(&cancel);
    actions.append(&save);
    content.append(&grid);
    content.append(&hint);
    content.append(&actions);
    dialog.set_child(Some(&content));

    let dialog_close = dialog.clone();
    cancel.connect_clicked(move |_| dialog_close.close());
    let dialog_close = dialog.clone();
    let kind_input = kind.clone();
    let key_input = key.clone();
    let command_input = command.clone();
    save.connect_clicked(move |_| {
        let kind_value = kind_input.active_id().map(|s| s.to_string()).unwrap_or_else(|| "bindsym".into());
        let key_value = key_input.text().trim().to_string();
        let command_value = command_input.text().trim().to_string();
        if key_value.is_empty() || command_value.is_empty() {
            return;
        }
        on_save(kind_value, key_value, command_value);
        dialog_close.close();
    });
    dialog.present();
}

fn refresh_binding_list(list: &ListBox, text: &str, parent: &ApplicationWindow, config_text: Rc<RefCell<String>>) {
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }
    let bindings = keyboard::parse_bindings(text);
    for binding in bindings {
        let row = gtk::ListBoxRow::new();
        let line = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        line.add_css_class("list-row");
        let key_label = label(&binding.key, None);
        key_label.set_width_chars(19);
        key_label.set_ellipsize(gtk::pango::EllipsizeMode::End);
        let command_label = label(&binding.command, Some("muted"));
        command_label.set_hexpand(true);
        command_label.set_ellipsize(gtk::pango::EllipsizeMode::End);
        let edit = Button::with_label("Edit");
        let delete = Button::with_label("Delete");
        line.append(&key_label);
        line.append(&command_label);
        line.append(&edit);
        line.append(&delete);
        row.set_child(Some(&line));

        let current = binding.clone();
        let text_for_edit = config_text.clone();
        let list_for_edit = list.clone();
        let parent_for_edit = parent.clone();
        edit.connect_clicked(move |_| {
            let state = text_for_edit.clone();
            let list = list_for_edit.clone();
            let parent = parent_for_edit.clone();
            let existing = current.clone();
            build_binding_editor(&parent_for_edit, "Edit shortcut", Some(current.clone()), move |kind, key, command| {
                let current_text = state.borrow().clone();
                let updated = keyboard::replace_binding_full(&current_text, &existing, &kind, &key, &command);
                *state.borrow_mut() = updated.clone();
                refresh_binding_list(&list, &updated, &parent, state.clone());
            });
        });

        let text_for_delete = config_text.clone();
        let list_for_delete = list.clone();
        let parent_for_delete = parent.clone();
        delete.connect_clicked(move |_| {
            let current_text = text_for_delete.borrow().clone();
            let updated = keyboard::delete_binding(&current_text, &binding);
            *text_for_delete.borrow_mut() = updated.clone();
            refresh_binding_list(&list_for_delete, &updated, &parent_for_delete, text_for_delete.clone());
        });
        list.append(&row);
    }
}

fn build_keyboard_page(parent: &ApplicationWindow) -> gtk::Box {
    let page = gtk::Box::new(gtk::Orientation::Vertical, 14);
    page.append(&page_header(
        "Keyboard shortcuts",
        "Review and edit simple bindsym / bindcode entries in your main i3 config. The full file is validated before saving.",
        "PERSONALIZATION  /  KEYBOARD",
    ));
    let path = keyboard::find_i3_config();
    let initial = keyboard::read_config(&path).unwrap_or_default();
    let text_state = Rc::new(RefCell::new(initial.clone()));
    let disk_snapshot = Rc::new(RefCell::new(initial.clone()));

    let card = panel("Shortcut bindings");
    card.set_vexpand(true);
    let path_label = label(&format!("Config: {}", path.display()), Some("muted"));
    path_label.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
    card.append(&path_label);
    let list = ListBox::new();
    list.set_selection_mode(gtk::SelectionMode::None);
    list.add_css_class("panel-list");
    let scroll = gtk::ScrolledWindow::new();
    scroll.set_min_content_height(260);
    scroll.set_vexpand(true);
    scroll.set_child(Some(&list));
    card.append(&scroll);

    let actions = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let reload = Button::with_label("Reload from disk");
    let add = Button::with_label("Add shortcut");
    let save = Button::with_label("Save & reload i3");
    save.add_css_class("suggested-action");
    let spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    actions.append(&reload);
    actions.append(&add);
    actions.append(&spacer);
    actions.append(&save);
    card.append(&actions);
    page.append(&card);

    refresh_binding_list(&list, &initial, parent, text_state.clone());

    let list_reload = list.clone();
    let state_reload = text_state.clone();
    let snapshot_reload = disk_snapshot.clone();
    let parent_reload = parent.clone();
    let path_reload = path.clone();
    reload.connect_clicked(move |_| {
        match keyboard::read_config(&path_reload) {
            Ok(text) => {
                *state_reload.borrow_mut() = text.clone();
                *snapshot_reload.borrow_mut() = text.clone();
                refresh_binding_list(&list_reload, &text, &parent_reload, state_reload.clone());
            }
            Err(error) => show_message(&parent_reload, "Could not reload i3 config", &error, true),
        }
    });

    let list_add = list.clone();
    let state_add = text_state.clone();
    let parent_add = parent.clone();
    add.connect_clicked(move |_| {
        let state = state_add.clone();
        let list = list_add.clone();
        let parent = parent_add.clone();
        build_binding_editor(&parent_add, "Add shortcut", None, move |kind, key, command| {
            let updated = keyboard::add_binding(&state.borrow(), &kind, &key, &command);
            *state.borrow_mut() = updated.clone();
            refresh_binding_list(&list, &updated, &parent, state.clone());
        });
    });

    let state_save = text_state.clone();
    let snapshot_save = disk_snapshot.clone();
    let parent_save = parent.clone();
    let path_save = path.clone();
    save.connect_clicked(move |_| {
        let current = state_save.borrow().clone();
        let snapshot = snapshot_save.borrow().clone();
        match keyboard::save_config(&path_save, &snapshot, &current) {
            Ok(message) => {
                *snapshot_save.borrow_mut() = current.clone();
                show_message(&parent_save, "i3 configuration", &message, false);
            }
            Err(error) => show_message(&parent_save, "Could not save i3 config", &error, true),
        }
    });

    let note = label("Safety: this page edits only the main i3 config, creates a timestamped backup, validates with `i3 -C`, then writes atomically. Rofi and Polybar config files are not edited.", Some("help-text"));
    note.set_wrap(true);
    let note_box = gtk::Box::new(gtk::Orientation::Vertical, 0);
    note_box.add_css_class("help-box");
    note_box.append(&note);
    page.append(&note_box);
    page
}

fn parse_font_value(value: Option<&String>) -> (Option<String>, f64) {
    let Some(value) = value else { return (None, 10.0) };
    let mut words: Vec<&str> = value.split_whitespace().collect();
    let size = words.last().and_then(|word| word.parse::<f64>().ok()).unwrap_or(10.0);
    if words.last().is_some_and(|word| word.parse::<f64>().is_ok()) { words.pop(); }
    let family = words.join(" ");
    if family.is_empty() { (None, size.clamp(6.0, 24.0)) } else { (Some(family), size.clamp(6.0, 24.0)) }
}

fn load_appearance_controls(
    path: &std::path::Path,
    gtk_combo: &ComboBoxText,
    icon_combo: &ComboBoxText,
    cursor_combo: &ComboBoxText,
    font_combo: &ComboBoxText,
    font_size: &gtk::SpinButton,
    dark: &gtk::CheckButton,
    snapshot: &Rc<RefCell<String>>,
    status: &Label,
    parent: &ApplicationWindow,
) {
    match appearance::read_settings(path) {
        Ok((text, values)) => {
            *snapshot.borrow_mut() = text;
            let lists = [
                (gtk_combo, "gtk-theme-name", appearance::list_installed_themes("gtk")),
                (icon_combo, "gtk-icon-theme-name", appearance::list_installed_themes("icon")),
                (cursor_combo, "gtk-cursor-theme-name", appearance::list_installed_themes("cursor")),
            ];
            for (combo, key, items) in lists {
                combo.remove_all();
                combo.append(Some("__system_default__"), "System default");
                for item in &items { combo.append(Some(item), item); }
                let current = values.get(key);
                if let Some(current) = current {
                    if !items.iter().any(|item| item == current) {
                        combo.append(Some(current), &format!("{current} (configured)"));
                    }
                    combo.set_active_id(Some(current));
                } else {
                    combo.set_active_id(Some("__system_default__"));
                }
            }
            let (font, size) = parse_font_value(values.get("gtk-font-name"));
            let fonts = appearance::list_fonts();
            font_combo.remove_all();
            font_combo.append(Some("__system_default__"), "System default");
            for item in &fonts { font_combo.append(Some(item), item); }
            if let Some(ref current) = font {
                if !fonts.iter().any(|item| item == current) {
                    font_combo.append(Some(current), &format!("{current} (configured)"));
                }
                font_combo.set_active_id(Some(current));
            } else {
                font_combo.set_active_id(Some("__system_default__"));
            }
            font_size.set_value(size);
            font_size.set_sensitive(font.is_some());
            dark.set_active(values.get("gtk-application-prefer-dark-theme").is_some_and(|v| v.eq_ignore_ascii_case("true")));
            status.set_text("GTK 3 settings loaded");
        }
        Err(error) => show_message(parent, "Could not load Appearance", &error, true),
    }
}

fn build_appearance_page(parent: &ApplicationWindow) -> gtk::Box {
    let page = gtk::Box::new(gtk::Orientation::Vertical, 14);
    page.append(&page_header(
        "Appearance",
        "Choose themes and fonts already installed on this system. Changes are written to GTK 3 settings only.",
        "PERSONALIZATION  /  APPEARANCE",
    ));
    let path = appearance::settings_path();
    let (initial, _) = appearance::read_settings(&path).unwrap_or_default();
    let snapshot = Rc::new(RefCell::new(initial));

    let card = panel("GTK appearance");
    card.set_halign(gtk::Align::Fill);
    card.set_hexpand(true);
    let grid = gtk::Grid::new();
    grid.set_column_spacing(20);
    grid.set_row_spacing(14);
    let gtk_combo = ComboBoxText::new();
    let icon_combo = ComboBoxText::new();
    let cursor_combo = ComboBoxText::new();
    let font_combo = ComboBoxText::new();
    let font_size = gtk::SpinButton::with_range(6.0, 24.0, 0.5);
    font_size.set_digits(1);
    let dark = gtk::CheckButton::with_label("Prefer dark theme when supported");
    attach_field(&grid, 0, "GTK theme", &gtk_combo);
    attach_field(&grid, 1, "Icon theme", &icon_combo);
    attach_field(&grid, 2, "Cursor theme", &cursor_combo);
    let font_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    font_combo.set_hexpand(true);
    font_row.append(&font_combo);
    let size_label = label("Size", Some("muted"));
    font_row.append(&size_label);
    font_row.append(&font_size);
    attach_field(&grid, 3, "Font", &font_row);
    grid.attach(&dark, 1, 4, 1, 1);
    card.append(&grid);

    let actions = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let status = label("GTK 3 settings loaded", Some("muted"));
    status.set_hexpand(true);
    status.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
    let discard = Button::with_label("Discard changes");
    let restore = Button::with_label("Restore previous");
    let apply = Button::with_label("Apply");
    apply.add_css_class("suggested-action");
    actions.append(&status);
    actions.append(&discard);
    actions.append(&restore);
    actions.append(&apply);
    card.append(&actions);

    let note = label("Only ~/.config/gtk-3.0/settings.ini is changed. i3, Rofi, Polybar and GTK 4 settings are not touched. Restart GTK 3 applications to see changes. An XSettings daemon may override this file.", Some("help-text"));
    note.set_wrap(true);
    let note_box = gtk::Box::new(gtk::Orientation::Vertical, 0);
    note_box.add_css_class("help-box");
    note_box.append(&note);
    page.append(&card);
    page.append(&note_box);
    let path_label = label(&path.display().to_string(), Some("help-text"));
    path_label.set_selectable(true);
    path_label.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
    page.append(&path_label);

    load_appearance_controls(&path, &gtk_combo, &icon_combo, &cursor_combo, &font_combo, &font_size, &dark, &snapshot, &status, parent);

    let font_size_changed = font_size.clone();
    font_combo.connect_changed(move |combo| {
        font_size_changed.set_sensitive(combo.active_id().as_deref() != Some("__system_default__"));
    });

    let load_path = path.clone();
    let load_gtk = gtk_combo.clone();
    let load_icon = icon_combo.clone();
    let load_cursor = cursor_combo.clone();
    let load_font = font_combo.clone();
    let load_size = font_size.clone();
    let load_dark = dark.clone();
    let load_snapshot = snapshot.clone();
    let load_status = status.clone();
    let load_parent = parent.clone();
    discard.connect_clicked(move |_| load_appearance_controls(
        &load_path, &load_gtk, &load_icon, &load_cursor, &load_font, &load_size, &load_dark,
        &load_snapshot, &load_status, &load_parent,
    ));

    let apply_path = path.clone();
    let apply_snapshot = snapshot.clone();
    let apply_gtk = gtk_combo.clone();
    let apply_icon = icon_combo.clone();
    let apply_cursor = cursor_combo.clone();
    let apply_font = font_combo.clone();
    let apply_size = font_size.clone();
    let apply_dark = dark.clone();
    let apply_status = status.clone();
    let apply_parent = parent.clone();
    apply.connect_clicked(move |_| {
        let selected = |combo: &ComboBoxText| -> Option<String> {
            match combo.active_id().map(|s| s.to_string()).as_deref() {
                Some("__system_default__") | None => None,
                Some(value) => Some(value.to_string()),
            }
        };
        let mut updates = BTreeMap::new();
        updates.insert("gtk-theme-name".to_string(), selected(&apply_gtk));
        updates.insert("gtk-icon-theme-name".to_string(), selected(&apply_icon));
        updates.insert("gtk-cursor-theme-name".to_string(), selected(&apply_cursor));
        let font_value = selected(&apply_font).map(|family| format!("{family} {}", apply_size.value()));
        updates.insert("gtk-font-name".to_string(), font_value);
        updates.insert("gtk-application-prefer-dark-theme".to_string(), Some(if apply_dark.is_active() { "true" } else { "false" }.to_string()));

        let expected = apply_snapshot.borrow().clone();
        match appearance::save_settings(&apply_path, &expected, &updates) {
            Ok(_backup) => {
                let (text, _) = appearance::read_settings(&apply_path).unwrap_or_default();
                *apply_snapshot.borrow_mut() = text;
                apply_status.set_text("Saved · restart GTK 3 apps to see changes");
                show_message(&apply_parent, "Appearance saved", "GTK 3 appearance settings were saved. Restart affected applications to see the changes. i3, Rofi and Polybar files were not changed.", false);
            }
            Err(error) => show_message(&apply_parent, "Could not apply Appearance", &error, true),
        }
    });

    let restore_path = path.clone();
    let restore_snapshot = snapshot.clone();
    let restore_status = status.clone();
    let restore_parent = parent.clone();
    let restore_path2 = path.clone();
    let restore_gtk = gtk_combo.clone();
    let restore_icon = icon_combo.clone();
    let restore_cursor = cursor_combo.clone();
    let restore_font = font_combo.clone();
    let restore_size = font_size.clone();
    let restore_dark = dark.clone();
    restore.connect_clicked(move |_| match appearance::restore_previous(&restore_path) {
        Ok(backup) => {
            load_appearance_controls(&restore_path2, &restore_gtk, &restore_icon, &restore_cursor, &restore_font, &restore_size, &restore_dark, &restore_snapshot, &restore_status, &restore_parent);
            show_message(&restore_parent, "Previous Appearance restored", &format!("Restored from {}. Restart GTK 3 apps to see the changes.", backup.display()), false);
        }
        Err(error) => show_message(&restore_parent, "Could not restore Appearance", &error, true),
    });
    page
}

#[derive(Clone)]
struct MetricWidgets {
    value: Label,
    detail: Label,
    bar: ProgressBar,
}

fn metric(title: &str) -> (gtk::Box, MetricWidgets) {
    let card = gtk::Box::new(gtk::Orientation::Vertical, 8);
    card.add_css_class("metric-panel");
    card.append(&label(title, Some("section-title")));
    let value = label("Measuring…", Some("metric-value"));
    let detail = label("Reading system data", Some("metric-detail"));
    detail.set_wrap(true);
    let bar = ProgressBar::new();
    bar.set_fraction(0.0);
    card.append(&value);
    card.append(&detail);
    card.append(&bar);
    (card, MetricWidgets { value, detail, bar })
}

#[derive(Default)]
struct SystemState {
    cpu_previous: Option<system::CpuSample>,
    network_previous: Option<system::NetworkSample>,
    network_time: Option<Instant>,
}

#[derive(Clone)]
struct SystemWidgets {
    cpu: MetricWidgets,
    memory: MetricWidgets,
    storage: MetricWidgets,
    network: MetricWidgets,
    os: Label,
    kernel: Label,
    cpu_model: Label,
    gpu: Label,
    temperature: Label,
    session: Label,
    uptime: Label,
    updated: Label,
}

fn update_system_widgets(widgets: &SystemWidgets, state: &Rc<RefCell<SystemState>>) {
    let current_cpu = system::read_cpu_sample();
    if let Some(current) = current_cpu {
        let percent = system::cpu_percent(state.borrow().cpu_previous, current);
        state.borrow_mut().cpu_previous = Some(current);
        if let Some(percent) = percent {
            widgets.cpu.value.set_text(&format!("{percent:.0}%"));
            widgets.cpu.detail.set_text(&system::cpu_model());
            widgets.cpu.bar.set_fraction(percent / 100.0);
        } else {
            widgets.cpu.value.set_text("Measuring…");
            widgets.cpu.detail.set_text("Waiting for the next CPU sample");
            widgets.cpu.bar.set_fraction(0.0);
        }
    } else {
        widgets.cpu.value.set_text("Unavailable");
        widgets.cpu.detail.set_text("Could not read /proc/stat");
    }

    if let Some((total, used, available)) = system::read_memory() {
        let percent = if total > 0 { used as f64 / total as f64 * 100.0 } else { 0.0 };
        widgets.memory.value.set_text(&format!("{} / {}", system::format_bytes(used), system::format_bytes(total)));
        widgets.memory.detail.set_text(&format!("{percent:.0}% used · {} available · MemAvailable", system::format_bytes(available)));
        widgets.memory.bar.set_fraction((percent / 100.0).clamp(0.0, 1.0));
    } else {
        widgets.memory.value.set_text("Unavailable");
        widgets.memory.detail.set_text("Could not read /proc/meminfo");
        widgets.memory.bar.set_fraction(0.0);
    }

    if let Some((used, total, available)) = system::read_disk() {
        let percent = if total > 0 { used as f64 / total as f64 * 100.0 } else { 0.0 };
        widgets.storage.value.set_text(&format!("{} / {}", system::format_bytes(used), system::format_bytes(total)));
        widgets.storage.detail.set_text(&format!("{percent:.0}% used · {} available on /", system::format_bytes(available)));
        widgets.storage.bar.set_fraction((percent / 100.0).clamp(0.0, 1.0));
    } else {
        widgets.storage.value.set_text("Unavailable");
        widgets.storage.detail.set_text("Could not read root filesystem usage (df)");
        widgets.storage.bar.set_fraction(0.0);
    }

    let now = Instant::now();
    if let Some(current) = system::read_network_sample() {
        let mut state = state.borrow_mut();
        if let (Some(previous), Some(previous_time)) = (state.network_previous, state.network_time) {
            let elapsed = now.duration_since(previous_time).as_secs_f64().max(0.001);
            let rx = current.received.saturating_sub(previous.received) as f64 / elapsed;
            let tx = current.sent.saturating_sub(previous.sent) as f64 / elapsed;
            widgets.network.value.set_text(&format!("↓ {}/s    ↑ {}/s", system::format_bytes(rx as u64), system::format_bytes(tx as u64)));
            widgets.network.detail.set_text("Aggregated across non-loopback interfaces");
            widgets.network.bar.set_fraction(0.0);
        } else {
            widgets.network.value.set_text("Measuring…");
            widgets.network.detail.set_text("Waiting for the next network sample");
        }
        state.network_previous = Some(current);
        state.network_time = Some(now);
    } else {
        widgets.network.value.set_text("Unavailable");
        widgets.network.detail.set_text("Could not read /proc/net/dev");
    }

    static STATIC_INFO: OnceLock<(String, String, String, String, String)> = OnceLock::new();
    let static_info = STATIC_INFO.get_or_init(|| {
        let kernel = std::process::Command::new("uname").arg("-r").output().ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .filter(|value| !value.is_empty()).unwrap_or_else(|| "unknown kernel".into());
        let session = format!("{} / {}", std::env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "x11".into()), std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_else(|_| "i3".into()));
        (system::os_name(), kernel, system::cpu_model(), system::gpu_name(), session)
    });
    widgets.os.set_text(&static_info.0);
    widgets.kernel.set_text(&static_info.1);
    widgets.cpu_model.set_text(&static_info.2);
    widgets.gpu.set_text(&static_info.3);
    widgets.temperature.set_text(&system::cpu_temperature());
    widgets.session.set_text(&static_info.4);
    widgets.uptime.set_text(&system::uptime());
    let now_text = chrono_free_clock();
    widgets.updated.set_text(&format!("Read-only · refreshed {now_text}"));
}

fn chrono_free_clock() -> String {
    let output = std::process::Command::new("date").arg("+%H:%M:%S").output();
    output.ok().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).filter(|s| !s.is_empty()).unwrap_or_else(|| "now".into())
}

fn detail_row(grid: &gtk::Grid, row: i32, name: &str, value: &Label) {
    let key = label(name, Some("muted"));
    key.set_valign(gtk::Align::Start);
    grid.attach(&key, 0, row, 1, 1);
    value.set_xalign(1.0);
    value.set_hexpand(true);
    value.set_selectable(true);
    grid.attach(value, 1, row, 1, 1);
}

fn build_system_page() -> (gtk::Box, SystemWidgets, Rc<RefCell<SystemState>>) {
    let page = gtk::Box::new(gtk::Orientation::Vertical, 14);
    page.append(&page_header(
        "System information",
        "Live resource usage and hardware details. Values are read from Linux system interfaces; nothing is changed.",
        "SYSTEM  /  OVERVIEW",
    ));
    let grid = gtk::Grid::new();
    grid.set_column_spacing(14);
    grid.set_row_spacing(14);
    let (cpu_card, cpu) = metric("CPU usage");
    let (memory_card, memory) = metric("Memory");
    let (storage_card, storage) = metric("Root storage");
    let (network_card, network) = metric("Network throughput");
    grid.attach(&cpu_card, 0, 0, 1, 1);
    grid.attach(&memory_card, 1, 0, 1, 1);
    grid.attach(&storage_card, 0, 1, 1, 1);
    grid.attach(&network_card, 1, 1, 1, 1);
    page.append(&grid);

    let details_card = panel("Hardware and software");
    let details = gtk::Grid::new();
    details.set_column_spacing(24);
    details.set_row_spacing(10);
    let os = label("—", None);
    let kernel = label("—", None);
    let cpu_model = label("—", None);
    let gpu = label("—", None);
    let temperature = label("—", None);
    let session = label("—", None);
    let uptime = label("—", None);
    detail_row(&details, 0, "Operating system", &os);
    detail_row(&details, 1, "Kernel", &kernel);
    detail_row(&details, 2, "CPU", &cpu_model);
    detail_row(&details, 3, "GPU", &gpu);
    detail_row(&details, 4, "CPU temperature", &temperature);
    detail_row(&details, 5, "Session", &session);
    detail_row(&details, 6, "Uptime", &uptime);
    details_card.append(&details);
    let updated = label("Read-only · waiting for first sample", Some("help-text"));
    details_card.append(&updated);
    page.append(&details_card);

    let widgets = SystemWidgets { cpu, memory, storage, network, os, kernel, cpu_model, gpu, temperature, session, uptime, updated };
    let state = Rc::new(RefCell::new(SystemState::default()));
    update_system_widgets(&widgets, &state);
    let state_timer = state.clone();
    let widgets_timer = widgets.clone();
    glib::timeout_add_seconds_local(2, move || {
        // Keep sampling even while the page is hidden so CPU/network rates remain interval-based.
        update_system_widgets(&widgets_timer, &state_timer);
        glib::ControlFlow::Continue
    });
    (page, widgets, state)
}

fn build_ui(app: &Application) {
    install_css();
    let window = ApplicationWindow::builder()
        .application(app)
        .title("Minimal Settings")
        .default_width(980)
        .default_height(700)
        .build();

    let root = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    root.add_css_class("root");
    window.set_child(Some(&root));

    let sidebar = gtk::Box::new(gtk::Orientation::Vertical, 7);
    sidebar.set_size_request(196, -1);
    sidebar.add_css_class("sidebar");
    root.append(&sidebar);

    let brand = gtk::Box::new(gtk::Orientation::Vertical, 3);
    brand.set_margin_bottom(22);
    brand.append(&label("Minimal Settings", Some("brand")));
    brand.append(&label("ARCH LINUX  ·  i3wm", Some("eyebrow")));
    sidebar.append(&brand);
    sidebar.append(&label("CONFIGURATION", Some("eyebrow")));

    let body = gtk::Box::new(gtk::Orientation::Vertical, 0);
    body.set_margin_top(24);
    body.set_margin_bottom(24);
    body.set_margin_start(30);
    body.set_margin_end(32);
    body.set_hexpand(true);
    body.set_vexpand(true);
    root.append(&body);

    let stack = Stack::new();
    stack.set_transition_type(gtk::StackTransitionType::None);
    stack.set_hexpand(true);
    stack.set_vexpand(true);
    body.append(&stack);

    let display_page = build_display_page(&window);
    let keyboard_page = build_keyboard_page(&window);
    let appearance_page = build_appearance_page(&window);
    let (system_page, _system_widgets, _system_state) = build_system_page();
    stack.add_named(&display_page, Some("display"));
    stack.add_named(&keyboard_page, Some("keyboard"));
    stack.add_named(&appearance_page, Some("appearance"));
    stack.add_named(&system_page, Some("system"));
    stack.add_named(&pages::build_power_page(&window), Some("power"));
    stack.add_named(&pages::build_backup_page(&window), Some("backup"));
    stack.set_visible_child_name("display");

    let nav_items = [
        ("Display", "display", "video-display-symbolic"),
        ("Keyboard", "keyboard", "input-keyboard-symbolic"),
        ("Appearance", "appearance", "preferences-desktop-theme-symbolic"),
        ("Power & screen", "power", "system-shutdown-symbolic"),
        ("Backup & restore", "backup", "document-save-symbolic"),
        ("System", "system", "computer-symbolic"),
    ];
    let nav_buttons: Rc<RefCell<Vec<(String, Button)>>> = Rc::new(RefCell::new(Vec::new()));
    for (title, page_name, icon_name) in nav_items {
        let button = Button::new();
        button.add_css_class("nav-button");
        if page_name == "display" { button.add_css_class("selected"); }
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 9);
        let icon = gtk::Image::from_icon_name(icon_name);
        icon.set_pixel_size(14);
        row.append(&icon);
        row.append(&label(title, None));
        button.set_child(Some(&row));
        let target_stack = stack.clone();
        let all_buttons = nav_buttons.clone();
        let target = page_name.to_string();
        button.connect_clicked(move |clicked| {
            target_stack.set_visible_child_name(&target);
            for (name, nav) in all_buttons.borrow().iter() {
                if name == &target { nav.add_css_class("selected"); }
                else { nav.remove_css_class("selected"); }
            }
            clicked.add_css_class("selected");
        });
        sidebar.append(&button);
        nav_buttons.borrow_mut().push((page_name.to_string(), button));
    }

    let spacer = gtk::Box::new(gtk::Orientation::Vertical, 0);
    spacer.set_vexpand(true);
    sidebar.append(&spacer);
    sidebar.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
    sidebar.append(&label("SESSION", Some("eyebrow")));
    sidebar.append(&label("i3 · X11", Some("muted")));

    window.present();
}

fn main() -> glib::ExitCode {
    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    app.run()
}
