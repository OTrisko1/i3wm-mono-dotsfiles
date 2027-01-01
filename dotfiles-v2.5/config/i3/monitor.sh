#!/usr/bin/env bash
# Each monitor uses the choice saved by Menu Settings (monitors.conf).
# Without a saved choice, use the highest refresh rate at the current resolution.
conf="${XDG_CONFIG_HOME:-$HOME/.config}/i3/monitors.conf"
xrandr | awk '
/ connected/ {out=$1; next}
/disconnected/ {out=""; next}
out && /\*/ {
  best=0
  for (i=2;i<=NF;i++) { r=$i; gsub(/[*+]/,"",r); if (r+0>best+0) best=r }
  if (best+0>0) print out, $1, best
  out=""
}' | while read -r o m r; do
  saved=$(awk -v o="$o" '$1==o {print $2, $3}' "$conf" 2>/dev/null | tail -n1)
  if [ -n "$saved" ]; then
    read -r sm sr <<<"$saved"
    xrandr --output "$o" --mode "$sm" --rate "$sr" && continue
  fi
  xrandr --output "$o" --mode "$m" --rate "$r"
done
