#!/usr/bin/env bash
# Shortcuts are read from the i3 config, so the list is always accurate.
conf="${XDG_CONFIG_HOME:-$HOME/.config}/i3/config"
awk -v t="$(awk '$1=="set" && $2=="$term" {print $3}' "$conf")" '/^mode /{m=1} m && /^}/{m=0; next}
  !m && /^bindsym /{ sub(/^bindsym +/,""); key=$1; $1=""; sub(/^ +/,"");
    sub(/^exec +(--no-startup-id +)?/,""); gsub(/\$mod/,"Super",key); gsub(/\$term/,t); printf "%-26s %s\n", key, $0 }' "$conf" |
  rofi -dmenu -i -p Shortcut -theme-str 'window {width: 760px;} listview {lines: 14;} element-icon {enabled: false;}' >/dev/null
