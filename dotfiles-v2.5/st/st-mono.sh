#!/usr/bin/env bash
# monochrome, slightly transparent st (through picom, no patches)
set -euo pipefail
[ "$EUID" -ne 0 ] || { echo "Do not run this with sudo."; exit 1; }
dir="${ST_DIR:-$HOME/st}"
sudo pacman -S --needed base-devel git libx11 libxft python ttf-jetbrains-mono-nerd
[ "${NO_PICOM:-0}" = 1 ] || sudo pacman -S --needed picom
[ -d "$dir" ] || git clone https://git.suckless.org/st "$dir"
cd "$dir"
[ -f config.h ] && cp config.h "config.h.bak-$(date +%Y%m%d-%H%M%S)"
cp config.def.h config.h

python3 - <<'PY'
import re
s = open('config.h').read()
def sub(pat, new):
    global s
    s, n = re.subn(pat, lambda m: new, s, count=1, flags=re.M | re.S)
    assert n == 1, "unexpected config.def.h: " + pat
colors = ['#262626','#8a8a8a','#a8a8a8','#bcbcbc','#7c7c7c','#969696','#b2b2b2','#d0d0d0',
          '#5a5a5a','#9e9e9e','#bcbcbc','#d0d0d0','#909090','#aaaaaa','#c6c6c6','#eeeeee']
extra = ['#e0e0e0','#555555','#d0d0d0','#101010']  # 256..259
sub(r'^static const char \*colorname\[\] = \{.*?\n\};',
    'static const char *colorname[] = {\n' + ''.join(f'\t"{c}",\n' for c in colors)
    + '\t[255] = 0,\n' + ''.join(f'\t"{c}",\n' for c in extra) + '};')
sub(r'^unsigned int defaultfg = \d+;', 'unsigned int defaultfg = 258;')
sub(r'^unsigned int defaultbg = \d+;', 'unsigned int defaultbg = 259;')
sub(r'^unsigned int defaultcs = \d+;', 'unsigned int defaultcs = 256;')
sub(r'^static char \*font = [^\n]*;', 'static char *font = "JetBrainsMono Nerd Font:pixelsize=14:antialias=true:autohint=true";')
sub(r'^static int borderpx = \d+;', 'static int borderpx = 16;')
open('config.h', 'w').write(s)
PY
sudo make clean install

if [ "${NO_PICOM:-0}" != 1 ]; then
p="$HOME/.config/picom/picom.conf"
mkdir -p "$(dirname "$p")"; touch "$p"
if grep -q '^opacity-rule' "$p"; then
  echo "picom.conf already has an opacity-rule, add this manually: \"85:class_g = 'st-256color'\""
else
  echo "opacity-rule = [ \"85:class_g = 'st-256color'\" ];" >> "$p"
fi
pkill -x picom || true
sleep 0.5
picom -b || echo "picom failed to start, run: picom"
fi
echo "Done. Open a new st window."
