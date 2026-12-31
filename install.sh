#!/usr/bin/env bash
set -euo pipefail
[ "$EUID" -ne 0 ] || { echo "Jangan pake sudo."; exit 1; }
cd "$(dirname "$0")"
sudo pacman -S --needed i3-wm i3lock polybar rofi alacritty thunar fastfetch feh picom dunst \
  flameshot playerctl pavucontrol pacman-contrib brightnessctl libpulse xorg-xrandr ttf-jetbrains-mono-nerd \
  gtk3 gtk4 pkgconf base-devel fontconfig pciutils adwaita-icon-theme firefox xorg-xset xss-lock
# Build dulu, sebelum config apa pun diubah.
command -v cargo >/dev/null || sudo pacman -S --needed rust
echo "==> Compile menu settings (pertama kali bisa beberapa menit)"
cargo build --release --locked --manifest-path settings/Cargo.toml
stamp=$(date +%Y%m%d-%H%M%S)
bak="$HOME/.dotfiles-backup/$stamp"
mkdir -p "$bak" "$HOME/.config" "$HOME/Pictures/Wallpapers"
for d in config/*; do
  n=$(basename "$d")
  [ -e "$HOME/.config/$n" ] && cp -a "$HOME/.config/$n" "$bak/"
  mkdir -p "$HOME/.config/$n"
  cp -a "$d/." "$HOME/.config/$n/"
done
# Setting power & layar yang udah lu atur jangan ketimpa.
if [ -e "$bak/i3/power.sh" ]; then cp "$bak/i3/power.sh" "$HOME/.config/i3/power.sh"; fi
chmod +x "$HOME"/.config/i3/power.sh "$HOME"/.config/i3/monitor.sh "$HOME"/.config/polybar/launch.sh \
  "$HOME"/.config/rofi/wallpaper.sh "$HOME"/.config/rofi/power.sh
if [ -d wallpapers ]; then cp wallpapers/* "$HOME/Pictures/Wallpapers/"; fi
mkdir -p "$HOME/.local/bin"
if [ -e "$HOME/.local/bin/minimal-settings-i3" ]; then cp "$HOME/.local/bin/minimal-settings-i3" "$bak/"; fi
install -m 755 "${CARGO_TARGET_DIR:-settings/target}/release/minimal-settings-i3" "$HOME/.local/bin/minimal-settings-i3"
rm -f "$HOME/.fehbg"
if ! grep -q '^fastfetch' "$HOME/.bashrc" 2>/dev/null; then echo 'fastfetch' >> "$HOME/.bashrc"; fi
i3 -C
i3-msg restart >/dev/null 2>&1 || true
echo "Beres. Backup: $bak"
echo "Logout lalu login lagi biar picom dan dunst ikut jalan."
