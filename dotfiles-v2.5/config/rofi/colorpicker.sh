#!/usr/bin/env bash
color=$(xcolor) || exit 0
printf '%s' "$color" | xclip -selection clipboard
notify-send -t 2500 "Color copied" "$color"
