#!/usr/bin/env bash
dir="$HOME/Pictures/Wallpapers"
shopt -s nullglob nocaseglob
files=("$dir"/*.{jpg,jpeg,png})
if [ "${1:-}" = "--restore" ]; then
  if [ -x "$HOME/.fehbg" ] && "$HOME/.fehbg"; then exit 0; fi
  if [ -e "$dir/wired.jpg" ]; then exec feh --bg-fill "$dir/wired.jpg"; fi
  if [ ${#files[@]} -gt 0 ]; then exec feh --bg-fill "${files[0]}"; fi
  exec xsetroot -solid "#151515"
fi
if [ ${#files[@]} -eq 0 ]; then
  mkdir -p "$dir"
  exec notify-send "No wallpapers yet" "Put images in ~/Pictures/Wallpapers"
fi
pilih=$(for f in "${files[@]}"; do printf '%s\0icon\x1f%s\n' "$(basename "$f")" "$f"; done |
  rofi -dmenu -i -p Wallpaper -show-icons -theme "$HOME/.config/rofi/wall.rasi")
[ -n "$pilih" ] && feh --bg-fill "$dir/$pilih"
