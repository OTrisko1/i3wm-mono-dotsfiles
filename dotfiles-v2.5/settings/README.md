# Minimal Settings for i3 — Rust + GTK4 (Monochrome Dark)

A small native GTK4 settings utility for Arch Linux running i3 on X11. This is version 0.3.0 of the Rust rewrite of the earlier Python prototype, with a restrained monochrome-dark interface: neutral grays, thin separators, compact navigation, and no gradients or colored dashboard accents.

## v0.2.0 visual update

- Replaced blue/colored accents with a neutral grayscale palette.
- Removed rounded dashboard-style surfaces and used thin separators instead.
- Reduced sidebar width, icon size, and overall spacing for a compact desktop utility layout.
- Kept Display, Keyboard, Appearance, and System behavior unchanged.

## Interface direction

The UI uses a neutral grayscale palette, compact spacing, square/low-radius controls, thin dividers, and a simple left navigation. The visual refresh does not change system behavior or add new configuration writes.

## Pages included

- **Display** — reads connected outputs/modes through `xrandr`; Apply changes the current X11 session only. It does not write an autorandr profile, i3 config, or startup file.
- **Keyboard** — lists and edits simple `bindsym` / `bindcode` lines in the main i3 config file. Save first checks that the file has not changed since it was loaded, validates a temporary candidate with `i3 -C`, creates a timestamped backup, and atomically replaces the config. It then asks the running i3 process to reload. It does not edit Rofi or Polybar files.
- **Appearance** — lists installed GTK 3 themes, icon themes, cursor themes, and fonts. Apply only writes the five supported keys in `~/.config/gtk-3.0/settings.ini` (or `$XDG_CONFIG_HOME/gtk-3.0/settings.ini`), after backing up the file. It does not change GTK 4, i3, Rofi, or Polybar settings. Some desktop settings daemons may override GTK settings.
- **System Information** — read-only CPU, RAM, root filesystem, network throughput, GPU, temperature, kernel, session, and uptime information. CPU and network rates are calculated from samples. RAM used is calculated as `MemTotal - MemAvailable`.

## Important limitations

- This app targets **X11 + i3**, not Wayland or Hyprland.
- The Keyboard page handles straightforward `bindsym` and `bindcode` lines in the main config file. It is not a full i3 config editor: complex constructs, included config fragments, modes, and unusual formatting may not be represented in its list. The full file is still passed to `i3 -C` before saving.
- Appearance settings in this version are GTK 3 settings only. Restart affected GTK 3 apps to see changes. If an XSettings daemon is running, it may override `settings.ini`.
- Display mode changes are temporary and may reset at logout/reboot.
- System Information is informational; GPU names may need `pciutils`, and temperature readings depend on kernel/hardware sensor exposure.
- No program can promise zero bugs on every machine. Build and test this version before replacing the existing Python launcher.

## Install build dependencies on Arch Linux

```bash
sudo pacman -S --needed rust gtk4 pkgconf base-devel xorg-xrandr i3-wm fontconfig pciutils
```

`pciutils` is optional for GPU model-name detection. The app itself can show a fallback when `lspci` is unavailable.

## Install

Dipasang lewat `install.sh` di root repo. Untuk tes tanpa memasang: `cargo test && cargo run --release`.

## Baru di v0.3.0

- **Power & screen:** auto-lock, layar mati, dan keep awake (`~/.config/i3/power.sh`).
- **Backup & restore:** folder config desktop, disimpan di `~/.dotfiles-backup/`.

## Runtime tools used

- `xrandr` for Display
- `i3 -C` and `i3-msg reload` for the explicit Keyboard Save action
- `fc-list` for installed font names (falls back to generic names if unavailable)
- `lspci` for optional GPU names
- `df`, `uname`, and `date` for system details
