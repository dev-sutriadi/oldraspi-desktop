# Desktop shell

## Purpose
The shell is the user-facing layer connecting installed applications into a coherent session. It does not replace the X server or window manager.

## First prototype
1. Application launcher populated from installed desktop entries.
2. Compact panel.
3. Task list for open windows.
4. Low-frequency clock.
5. Logout/reboot/shutdown actions with confirmation and system authorization.

Defer notifications, applets, elaborate settings, animations, compositing, and theme engines.

## Runtime behavior
- Run as an unprivileged user.
- Launch applications asynchronously.
- Prefer X11 events; avoid aggressive polling.
- Handle missing executables and malformed desktop entries gracefully.
- A failed app launch must not terminate the shell.
- Avoid excessive SD-card logging.

## Startup and recovery
Use a documented X11 session mechanism. Provide a recovery route to a text console. Inspect and back up current startup configuration before changing boot/session behavior.

## Implementation
Rust and x11rb are preferred candidates, subject to measurements. Keep launcher, panel, and task-list logic separable and testable.