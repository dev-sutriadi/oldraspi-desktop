# Roadmap

A phase is complete only when its exit criteria are met and evidence is recorded.

## Phase 0 — Baseline
- [x] Create umbrella repository and foundational documentation.
- [ ] Audit existing application repositories, branches, tags, workflows, dependencies, and release assets.
- [ ] Record exact Pi model/RAM, Alpine release, kernel, X server, display depth, input devices, and storage.
- [ ] Verify installed window manager and X session startup; do not assume either.

## Phase 1 — Application stability
- [ ] Resolve known runtime issues.
- [ ] Build ARMv6-compatible release artifacts.
- [ ] Test each candidate application on the actual Pi 1.
- [ ] Record startup, functional, stability, and memory observations.

Exit: each application planned for the first preview is device-tested or explicitly marked experimental.

## Phase 2 — Integration contract
- [ ] Standardize executable names, desktop entries, icons, help/version behavior, and error handling.
- [ ] Define file-opening arguments and MIME associations only where implemented.
- [ ] Ensure applications remain independently buildable and releasable.

Exit: applications can be discovered and launched without hard-coded per-app paths.

## Phase 3 — Desktop shell
- [x] Implement a small application launcher (Start menu and Run dialog in `rdesk`).
- [x] Add panel/task list for open windows.
- [x] Add clock and basic session actions.
- [x] Support keyboard and mouse navigation.
- [x] Implement an optional integrated window manager (`rdesk --wm`); retain IceWM fallback.

Exit: users can launch, see, and switch between applications reliably.

## Phase 4 — Session integration
- [x] Document rdesk setup, undo, and fallback behavior for the X11 session.
- [ ] Verify startup, rollback, and recovery on the current physical Pi 1 image.
- [ ] Add only necessary display/input configuration.
- [x] Keep session actions delegated to existing system utilities rather than duplicating Alpine services.

Exit: graphical session starts and exits predictably without compromising system recovery.

## Phase 5 — Optimization and preview
- [ ] Measure startup, idle/peak RSS, CPU use, and responsiveness on the physical Pi 1 (existing RSS figures are from x86_64 and must not be treated as Pi measurements).
- [ ] Optimize redraws, allocations, polling, and logging based on evidence.
- [x] Publish tagged ARMv6 previews with install, rollback, checksums, and test instructions (latest observed: rdesk v0.12.0).
- [ ] Validate the latest release v0.12.0 on physical Pi 1 before declaring it tested.

## Later
Settings utility, file associations, removable media, wallpaper configuration, localization, and possibly a custom window manager. A custom WM is deferred unless an existing one demonstrably blocks project goals.

## Scope rule
Do not build every component at once. Validate existing applications, then implement the smallest useful shell.