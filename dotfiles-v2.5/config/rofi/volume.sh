#!/usr/bin/env bash
case "${1:-}" in
  up) pactl set-sink-volume @DEFAULT_SINK@ +5% ;;
  down) pactl set-sink-volume @DEFAULT_SINK@ -5% ;;
  mute) pactl set-sink-mute @DEFAULT_SINK@ toggle ;;
esac
vol=$(pactl get-sink-volume @DEFAULT_SINK@ | grep -o '[0-9]*%' | head -n1)
text="Volume $vol"
if LC_ALL=C pactl get-sink-mute @DEFAULT_SINK@ | grep -q yes; then text="Muted"; fi
notify-send -t 1200 -h string:x-dunst-stack-tag:volume -h "int:value:${vol%\%}" "$text"
