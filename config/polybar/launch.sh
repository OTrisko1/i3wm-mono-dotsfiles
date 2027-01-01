#!/usr/bin/env bash
pkill -u "$UID" -x polybar
while pgrep -u "$UID" -x polybar >/dev/null; do sleep 0.2; done
for d in /sys/class/power_supply/*; do
  case "$(cat "$d/type" 2>/dev/null)" in
    Battery) case "${d##*/}" in BAT*) export BATTERY="${d##*/}" ;; esac ;;
    Mains) export ADAPTER="${d##*/}" ;;
  esac
done
for m in $(polybar --list-monitors | cut -d: -f1); do
  MONITOR=$m polybar main >"/tmp/polybar-$m.log" 2>&1 &
done
