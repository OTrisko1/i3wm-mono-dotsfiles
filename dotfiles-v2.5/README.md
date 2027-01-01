# dotfiles-mono

![preview](screenshots/desktop.png)
Arch · i3wm · Polybar · Alacritty · Rofi · Fastfetch · Thunar

## Install
```bash
git clone https://github.com/OTrisko1/i3wm-mono-dotsfiles
cd i3wm-mono-dotsfiles
bash install.sh
```
The installer asks: pretty or low-RAM mode, Firefox, Menu Settings, and st.

- `bash check.sh` : collect info when something is wrong
- `bash uninstall.sh` : restore the config you had before

## Keybinding
| button | function |
|---|---|
| Super+F1 | show all shortcuts |
| Super+Enter | Alacritty |
| Super+i | st (if installed) |
| Super+d | Launcher |
| Super+e | Thunar |
| Super+o | Menu settings (if installed) |
| Super+Shift+w | wallpaper changer |
| Super+Shift+p | color picker |
| Super+Shift+s | screenshot |
| Super+z | hide/show polybar |
| Super+Shift+e | power menu |
| Super+Shift+q | close window |
| Super+Shift+Space | floating / tiling |
| Super+r | resize mode |

## Wallpaper
Put images in `~/Pictures/Wallpapers`, press Super+Shift+W, then click one.

## Requirements
- Arch Linux based distro (the installer uses `pacman`) with X11
- Menu Settings needs Rust 1.87+ (installed automatically; rustup users: `rustup default stable`)
- The installer replaces config with the same name (backup in `~/.dotfiles-backup/`) and adds `fastfetch` to `.bashrc`

## MESSAGE FROM ME
- if there are some bugs,please forgive me, because this is my first time i've made my own dotsfiles, Claude still helped a little and i did
the rest myself 
thanks for using my dotsfiles and give me star :) 
