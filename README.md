# dotfiles-mono

![preview](screenshots/desktop.png)
Arch · i3wm · Polybar · Alacritty · Rofi · Fastfetch · Thunar

## Install
```bash
git https:// github.com/OTrisko1/i3wm-mono-dotsfiles
cd i3wm-mono-dotsfiles
chmod +x install.sh
./install.sh
```

## ADDONS
Suckless Terminal/Simple terminal
lightweight terminal only ate 5 mb
''' HOW TO INSTALL:
- sudo pacman -S --needed base-devel git libx11 libxft
- git clone https://git.suckless.org/st ~/st
cd ~/st
- sudo make clean install
'''
open up the dotfiles-mono and then type
bash st-mono.sh
and now your simple terminal is ready!   
## Keybinding
| button | function |
|---|---|
| Super+Enter | Alacritty |
| Super+d | Launcher |
| Super+e | Thunar |
| Super+o | Menu settings (display, keyboard, System Information) |
| Super+Shift+w | wallpaper changer |
| Super+z | hide polybarr/show polybar |
| Super+Shift+e | Menu power |
| Super+Shift+q | close window |
| Super+Shift+Space | Floating / tiling |
| Super+r | Mode resize |
| Super+Shift+s | Screenshot |
| Super+I | simple terminal only 5mb ram
## how to change the wallpaper
first click Super+Shift+W and then click the wallpaper you want
and then click the M button and then click a Q button to confirm it

## Requirements
- any distro with X11 i3wm
- menu settings ('Super+O') need 'python','python-gobject','gtk3', and 'xorg-xrandr'

all dependency automatic installed with 'install.sh' . this script also installed firefox
change config with the same name (backup on '~/.dotfiles-backup/'),and adding 'fastfetch' to '.bashrc'
EOF

"" MESSAGE FROM ME
- if there are some bugs,please forgive me, because this is my first time i've made my own dotsfiles, Claude still helped a little and i did
the rest myself 
thanks for using my dotsfiles and give me star :) 
