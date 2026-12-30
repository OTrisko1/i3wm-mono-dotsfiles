#!/usr/bin/env bash
pilih=$(printf 'Lock\nLogout\nSuspend\nReboot\nShutdown\n' | rofi -dmenu -i -p Power)
case "$pilih" in
  Lock) i3lock -c 101010 ;;
  Logout) i3-msg exit ;;
  Suspend) i3lock -c 101010 && systemctl suspend ;;
  Reboot) systemctl reboot ;;
  Shutdown) systemctl poweroff ;;
esac
