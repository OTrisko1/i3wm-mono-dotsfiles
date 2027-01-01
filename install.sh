#!/usr/bin/env bash
set -euo pipefail
[ "$EUID" -ne 0 ] || { echo "Do not run this with sudo."; exit 1; }
cd "$(dirname "$0")"

ask() { # ask "question" default(y/n)
  local a=""; read -rp "$1 [$2] " a || true; a=${a:-$2}; [[ $a == [yY]* ]]; }

echo "Mode: 1) pretty (Picom: blur, shadows)  2) low RAM (no Picom, no song title)"
mode=""; read -rp "Choose [1] " mode || true
hemat=0; if [ "${mode:-1}" = 2 ]; then hemat=1; fi
firefox=0; if ask "Install Firefox?" y; then firefox=1; fi
settings=0; if ask "Install Menu Settings (needs Rust, compiling takes a few minutes)?" y; then settings=1; fi
st=0; if ask "Install the st terminal (Super+i)?" n; then st=1; fi

pkgs=(i3-wm i3lock polybar rofi alacritty thunar fastfetch feh dunst libnotify flameshot playerctl
  pavucontrol pacman-contrib brightnessctl libpulse xorg-xrandr xorg-xset xorg-xsetroot xss-lock
  xcolor xclip ttf-jetbrains-mono-nerd gtk3 adwaita-icon-theme)
[ $hemat = 1 ] || pkgs+=(picom)
[ $firefox = 0 ] || pkgs+=(firefox)
[ $settings = 0 ] || pkgs+=(gtk4 pkgconf base-devel fontconfig pciutils)
sudo pacman -S --needed "${pkgs[@]}"

# Build first, before any config is changed.
if [ $settings = 1 ]; then
  command -v cargo >/dev/null || sudo pacman -S --needed rust
  cargo build --release --locked --manifest-path settings/Cargo.toml
fi

root="$HOME/.dotfiles-backup"
stamp=$(date +%Y%m%d-%H%M%S)
bak="$root/$stamp"
while [ -e "$bak" ]; do sleep 1; stamp=$(date +%Y%m%d-%H%M%S); bak="$root/$stamp"; done
mkdir -p "$bak" "$HOME/.config" "$HOME/Pictures/Wallpapers" "$HOME/.local/bin"
for d in config/*; do
  n=$(basename "$d")
  if [ -e "$HOME/.config/$n" ]; then cp -a "$HOME/.config/$n" "$bak/"; fi
  mkdir -p "$HOME/.config/$n"
  cp -a "$d/." "$HOME/.config/$n/"
done
# Record the earliest backup (config from before these dotfiles) for uninstall.sh.
if [ ! -f "$root/.original" ]; then
  first=$(find "$root" -mindepth 1 -maxdepth 1 -type d -name '????????-??????' -printf '%f\n' | sort | head -n1)
  # After an uninstall, the "original" config is the current one.
  if [ -f "$root/.uninstalled" ]; then first=$stamp; rm "$root/.uninstalled"; fi
  echo "$first" > "$root/.original"
fi
if [ -e "$bak/i3/power.sh" ]; then cp "$bak/i3/power.sh" "$HOME/.config/i3/power.sh"; fi
chmod +x "$HOME"/.config/i3/*.sh "$HOME"/.config/polybar/launch.sh "$HOME"/.config/rofi/*.sh
shopt -s nullglob
walls=(wallpapers/*)
if [ ${#walls[@]} -gt 0 ]; then cp "${walls[@]}" "$HOME/Pictures/Wallpapers/"; fi

cfg="$HOME/.config/i3/config"
bar="$HOME/.config/polybar/config.ini"
if [ $hemat = 1 ]; then
  sed -i '/^exec .*picom/d' "$cfg"
  sed -i '/^modules-center/s/ *music gap//' "$bar"
  pkill -x picom || true
fi
if [ $firefox = 0 ] && ! command -v firefox >/dev/null; then sed -i '/^modules-left/s/ web / /' "$bar"; fi
if [ $settings = 1 ]; then
  app="$HOME/.local/bin/minimal-settings-i3"
  if [ -e "$app" ]; then cp "$app" "$bak/"; fi
  install -m 755 "${CARGO_TARGET_DIR:-settings/target}/release/minimal-settings-i3" "$app"
elif [ ! -x "$HOME/.local/bin/minimal-settings-i3" ]; then
  sed -i '/minimal-settings-i3/d' "$cfg"
  sed -i '/^modules-left/s/ settings / /' "$bar"
fi
if [ $st = 1 ]; then
  if NO_PICOM=$hemat bash st/st-mono.sh; then
    echo 'bindsym $mod+i exec st' >> "$cfg"
  else
    echo "st failed to install, continuing with the rest."
  fi
elif command -v st >/dev/null; then
  echo 'bindsym $mod+i exec st' >> "$cfg"
fi

rm -f "$HOME/.fehbg"
if ! grep -q '^fastfetch' "$HOME/.bashrc" 2>/dev/null; then
  echo 'fastfetch' >> "$HOME/.bashrc"
  touch "$root/.added-fastfetch"
fi
i3 -C
i3-msg restart >/dev/null 2>&1 || true
echo "Done. Backup: $bak"
echo "Log out and log back in. Then check: bash check.sh"
