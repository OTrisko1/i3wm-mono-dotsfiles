#!/usr/bin/env bash
# Set 144Hz di tiap monitor yang support (di resolusi yang lagi dipake)
xrandr | awk '
/ connected/ {out=$1; done=0; next}
/disconnected/ {out=""; next}
out && !done && /\*/ {
  done=1
  for (i=2;i<=NF;i++) { r=$i; gsub(/[*+]/,"",r); if (r>=143 && r<=145) { print out, $1, r; break } }
}' | while read -r o m r; do xrandr --output "$o" --mode "$m" --rate "$r"; done
