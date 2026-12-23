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
A compact classic desktop: one simple panel, application menu/launcher, task list, clock/status area, plain background, restrained colors, and minimal decoration. Final placement and theme depend on device testing.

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