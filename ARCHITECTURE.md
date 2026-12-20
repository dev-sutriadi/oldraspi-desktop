# Architecture

## Principles
1. ARMv6 compatibility is the primary constraint.
2. Minimize resident memory, CPU work, startup cost, and dependencies.
3. Reuse verified system components.
4. A successful build is not proof of hardware compatibility.
5. Applications run as independent processes.
6. Keep the base OS recoverable from a text console.

## Logical layers
~~~text
OldRaspi Desktop Shell
  launcher | panel/task list | clock | status/actions
OldRaspi Applications (separate processes)
  file manager | text editor | calculator | picture viewer
Existing X11 window manager
X server and graphics/input drivers
Alpine Linux | musl | BusyBox | OpenRC
Raspberry Pi 1 | ARMv6 | constrained memory
~~~

This is a logical design. Installed components and their configuration must be verified on the target.

## Shell and window manager
The shell provides application discovery, launching, panel, task list, clock, and session actions. The window manager controls top-level window placement, focus, stacking, and state. Keep these responsibilities separate.

Use the window manager already installed and verified on the device for the first prototype. IceWM may be evaluated, but must not be treated as installed until checked. Do not build a custom WM without a demonstrated need.

## Process model
- Each application is a separate process.
- Discover applications through desktop entry metadata where practical.
- Avoid high-frequency polling; prefer X11 events or low-frequency refresh.
- Application failure must not terminate the shell.

## Technology direction
- OS: Alpine Linux; init/service management: OpenRC.
- Display: X11 for the initial implementation.
- Language: Rust for new native components where appropriate.
- X11 access: x11rb is a preferred candidate.
- Rendering: lightweight software rendering where practical.
- Fonts: evaluate small rasterization libraries such as fontdue.
These are preferences, not requirements to add every dependency to every app.

## Filesystem conventions
Prefer standard locations: executables in /usr/bin; desktop entries in /usr/share/applications; icons in /usr/share/icons; system config in /etc/xdg; user config in ~/.config; user data in ~/.local/share.

## Security
Run the shell unprivileged. Shutdown/reboot must use the system authorization model. Never embed passwords or grant broad passwordless root access.