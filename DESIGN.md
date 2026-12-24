# Design principles

## Experience goals
The target is a small display and constrained CPU/memory. Prefer direct, predictable interaction over visual effects.

- Clear labels and recognizable icons.
- Few visible controls and compact layout.
- Keyboard and mouse support throughout.
- Legible text at the actual display resolution.
- No animation, transparency, blur, or compositing by default.
- Consistent window and application behavior.

## Initial visual direction
A compact classic desktop: one simple panel, application menu/launcher, task list, clock/status area, plain background, restrained colors, and minimal decoration, colored as described above. Final placement depends on device testing.

## Ruztpi identity
Chosen by the owner on 2026-12-24. Every application keeps the classic bevelled layout and takes these names, colors, and icons.

### Names
The name shown in menus, window titles, `.desktop` `Name=`, About text, and documentation is "Ruztpi ...". Executable names, APK package names, and repository names do not change.

| Command | Display name | Icon file (`assets/icons`) |
|---|---|---|
| `rdesk` | Ruztpi Desktop | `desktop` |
| `rfm` | Ruztpi File Manager | `fileman` |
| `rcalc` | Ruztpi Calculator | `calc` |
| `rterm` | Ruztpi Terminal | `terminal` |
| `rcontrol` | Ruztpi Control Panel | `cpanel` |
| `rpv` | Ruztpi Picture Viewer | `picview` |
| `rpad` | Ruztpi Text Editor | `editor` |
| `rbrowse` | Ruztpi Browser | `browser` |
| `rsol` | Ruztpi Solitaire | `solitaire` |
| `rblocks` | Ruztpi Blocks | `blocks` |
| `rmberry` | Ruztpi Marberry | `marberry` |
| `rpaint` | Ruztpi Paint | `ruztpi-paint` (in the application's repository) |
| `rapk` | Ruztpi APK Manager | `ruztpi-apkman` (in the application's repository) |
| `rtask` | Ruztpi Task Manager | `ruztpi-taskman` (in the application's repository) |
| `rclock` | Ruztpi Clock | `ruztpi-clock` (in the application's repository) |
| `rplay` | Ruztpi Player | `ruztpi-player` (in the application's repository) |
| `rdisk` | Ruztpi Disk | `ruztpi-disk` (in the application's repository) |
| `rpdf` | Ruztpi PDF | `ruztpi-pdf` (in the application's repository) |

"Tetris" is a trademark, so that game is shown as "Ruztpi Blocks".

### Palette
Values are exact on 16-bit (RGB565) displays.

| Role | Color |
|---|---|
| Panel, button, and menu face | `#ced7c5` |
| Bevel shadow, disabled text, menu banner | `#73866b` |
| Selection and active title bar (white text) | `#296931` |
| Inactive title bar (face-colored text) | `#5a6d52` |
| Desktop background | `#8c1842` |
| Highlight and field background | `#ffffff` |
| Text and outer bevel | `#000000` |

Accents inside applications:

| Role | Color |
|---|---|
| Berry red (destructive and clear keys, errors) | `#b8143c` |
| Berry dark (digits and strong accents) | `#5a1030` |
| Leaf dark (scientific and secondary functions) | `#1f5a2a` |
| Folder front, folder outline | `#e04870`, `#7b0a2c` |
| Terminal background, terminal text | `#3a1020`, `#fff3dc` |

### Icons
- Original artwork on a 32x32 grid. Do not copy or imitate the Raspberry Pi logo or Windows icons.
- Dark outline `#3a1020`, berry red bodies, leaf green details, cream or white paper.
- Each icon must stay recognizable at 16x16.
- Sources and generated PNG and ARGB files are in `assets/icons`; `make.py` regenerates them.
- An application sets `_NET_WM_ICON` with its 16x16 and 32x32 ARGB data, and ships PNG files for its `.desktop` `Icon=ruztpi-<icon file>` entry under `/usr/share/icons/hicolor/<size>x<size>/apps/`. No image library is needed at run time.
- For its icon in the Start menu, a new application also ships the 16x16 ARGB data (little endian, 1024 bytes) as `/usr/share/rdesk/icons/<Icon= name>.argb`, for example `ruztpi-taskman.argb`. `rdesk` 0.5.0 and later read it, so a new application needs no change in `rdesk`.

## Fonts
All applications use the DejaVu family (D-012), installed by `font-dejavu` under `/usr/share/fonts/dejavu/`.

| Use | Font | File |
|---|---|---|
| Menus, buttons, labels, dialogs | DejaVu Sans | `DejaVuSans.ttf`, `DejaVuSans-Bold.ttf` |
| Editor and terminal text | DejaVu Sans Mono | `DejaVuSansMono.ttf` |
| `rdesk` taskbar and menus | DejaVu Sans Condensed | `DejaVuSansCondensed.ttf`, `DejaVuSansCondensed-Bold.ttf` |

## Interaction
- Provide keyboard navigation and shortcuts for common actions.
- Long-running launches must not freeze the shell.
- Show feedback for delayed actions.
- Confirm destructive or privileged actions.
- Never rely on hover-only controls.

## Rendering
Redraw only changed regions, avoid continuous full-screen repaint, cache glyphs/icons where useful, bound image buffers, and avoid loading large icon/font collections without need.

## Accessibility
Maintain contrast, do not encode meaning by color alone, and keep UI text localizable.