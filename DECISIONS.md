# Architecture decision log

## D-001 — Umbrella repository
**Status:** Accepted. This repository owns desktop-wide architecture, roadmap, integration contracts, design rules, testing, decisions, and shell work. Applications remain in their own repositories.

## D-002 — Independent application releases
**Status:** Accepted. Each application keeps its source, CI, tags, and GitHub Releases. This avoids coupling unrelated app changes.

## D-003 — Raspberry Pi 1 / ARMv6 first
**Status:** Accepted. ARMv6 compatibility on real hardware is the primary constraint. Newer targets must not accidentally raise the baseline.

## D-004 — Alpine Linux and Rust
**Status:** Accepted as project direction. Alpine is the initial OS; Rust is preferred for new native components and suitable ports. Dependencies still require evaluation.

## D-005 — X11 initially
**Status:** Accepted. Use the existing X11 environment for the first shell.

## D-006 — Reuse an existing window manager
**Status:** Accepted. Use the manager installed and verified on the device. IceWM is only a candidate until its availability and behavior are checked. Do not build a custom WM without evidence of need.

## D-007 — Build is not hardware validation
**Status:** Accepted. Report build, artifact inspection, real-device execution, functional testing, and desktop integration separately.

## D-008 — GitHub Releases for testable binaries
**Status:** Accepted. Use tags and Releases with direct assets, checksums, and device instructions.

## D-009 — Minimal first shell
**Status:** Proposed. Start with launcher, task list/panel, clock, and safe session actions. Defer settings, wallpaper manager, and custom WM until the first prototype is tested.