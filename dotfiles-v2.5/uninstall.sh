#!/usr/bin/env bash
# Restore the config from before these dotfiles. System packages and wallpapers are kept.
set -euo pipefail
[ "$EUID" -ne 0 ] || { echo "Do not run this with sudo."; exit 1; }
cd "$(dirname "$0")"
root="$HOME/.dotfiles-backup"
[ -s "$root/.original" ] || { echo "No record of the original backup. Restore manually from $root"; exit 1; }
orig="$root/$(cat "$root/.original")"
[ -d "$orig" ] || { echo "The original backup is missing: $orig"; exit 1; }
a=""; read -rp "Restore config from $orig? [n] " a || true
[[ $a == [yY]* ]] || { echo "Cancelled."; exit 0; }
safe="$root/$(date +%Y%m%d-%H%M%S)-before-uninstall"
mkdir -p "$safe"
for d in config/*; do
  n=$(basename "$d")
  if [ -e "$HOME/.config/$n" ]; then mv "$HOME/.config/$n" "$safe/"; fi
  if [ -e "$orig/$n" ]; then cp -a "$orig/$n" "$HOME/.config/$n"; fi
done
app="$HOME/.local/bin/minimal-settings-i3"
if [ -e "$app" ]; then mv "$app" "$safe/"; fi
if [ -e "$orig/minimal-settings-i3" ]; then cp -a "$orig/minimal-settings-i3" "$app"; fi
if [ -f "$root/.added-fastfetch" ]; then
  sed -i '/^fastfetch$/d' "$HOME/.bashrc"
  rm "$root/.added-fastfetch"
fi
rm -f "$HOME/.fehbg" "$root/.original"
touch "$root/.uninstalled"
echo "Done. The dotfiles config was moved to $safe. Log out and log back in."
