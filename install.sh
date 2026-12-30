#!/usr/bin/env bash
set -euo pipefail
[ "$EUID" -ne 0 ] || { echo "Jangan pake sudo."; exit 1; }
cd "$(dirname "$0")"
sudo pacman -S --needed i3-wm i3lock polybar rofi alacritty thunar fastfetch feh picom dunst \
  flameshot playerctl pavucontrol pacman-contrib brightnessctl libpulse xorg-xrandr ttf-jetbrains-mono-nerd \
  gtk3 python python-gobject pciutils adwaita-icon-theme firefox
stamp=$(date +%Y%m%d-%H%M%S)
bak="$HOME/.dotfiles-backup/$stamp"
mkdir -p "$bak" "$HOME/.config" "$HOME/Pictures/Wallpapers"
for d in config/*; do
  n=$(basename "$d")
  [ -e "$HOME/.config/$n" ] && cp -a "$HOME/.config/$n" "$bak/"
  mkdir -p "$HOME/.config/$n"
  cp -a "$d/." "$HOME/.config/$n/"
done
chmod +x "$HOME"/.config/i3/monitor.sh "$HOME"/.config/polybar/launch.sh \
  "$HOME"/.config/rofi/wallpaper.sh "$HOME"/.config/rofi/power.sh
[ -d wallpapers ] && cp wallpapers/* "$HOME/Pictures/Wallpapers/"
mkdir -p "$HOME/.local/bin"
[ -e "$HOME/.local/bin/minimal-settings-i3" ] && cp "$HOME/.local/bin/minimal-settings-i3" "$bak/"
install -m 755 local/bin/minimal-settings-i3 "$HOME/.local/bin/minimal-settings-i3"
rm -f "$HOME/.fehbg"
if ! grep -q '^fastfetch' "$HOME/.bashrc" 2>/dev/null; then echo 'fastfetch' >> "$HOME/.bashrc"; fi
i3 -C
i3-msg restart >/dev/null 2>&1 || true
echo "Beres. Backup: $bak"
echo "Logout lalu login lagi biar picom dan dunst ikut jalan."
