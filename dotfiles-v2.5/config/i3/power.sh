#!/usr/bin/env bash
# Managed by Minimal Settings (Power & screen)
# lock_minutes=0
# screen_off_minutes=10

pkill -u "$UID" -x xss-lock
xset +dpms
xset dpms 0 0 600
xset s off
