#!/usr/bin/env bash
# Send this output when reporting a bug.
echo "== i3 config"; if i3 -C >/dev/null 2>&1; then echo OK; else i3 -C 2>&1; fi
echo "== Polybar"; grep -hE "error|warn" /tmp/polybar-*.log 2>/dev/null || echo "no errors"
echo "== Picom"; if pgrep -x picom >/dev/null; then echo running; else echo "not running (normal in low RAM mode)"; fi
echo "== Monitor"; xrandr 2>/dev/null | grep -E " connected|\*"
echo "== Commands"; for c in i3 polybar rofi alacritty thunar feh dunst notify-send xcolor xclip pactl; do
  command -v "$c" >/dev/null || echo "missing: $c"; done
echo "== RAM"; free -h
