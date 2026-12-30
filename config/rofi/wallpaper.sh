#!/usr/bin/env bash
dir="$HOME/Pictures/Wallpapers"
if [ "${1:-}" = "--restore" ]; then
  if [ -x "$HOME/.fehbg" ]; then exec "$HOME/.fehbg"; fi
  exec feh --bg-fill "$dir/wired.jpg"
fi
shopt -s nullglob nocaseglob
pilih=$(for f in "$dir"/*.{jpg,jpeg,png}; do
  [ -e "$f" ] && printf '%s\0icon\x1f%s\n' "$(basename "$f")" "$f"
done | rofi -dmenu -i -p "Wallpaper" -show-icons -theme "$HOME/.config/rofi/wall.rasi")
[ -n "$pilih" ] && feh --bg-fill "$dir/$pilih"
