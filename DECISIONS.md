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
**Status:** Accepted. Report build, artifact inspection, real-device execution, functional testing, APK publication, and desktop integration separately.

## D-008 — GitHub Releases for every testable build
**Status:** Accepted. Every testable build, including prereleases, gets a public GitHub Release with ARMv6 assets, SHA-256, changelog, and device instructions. Tags are created and pushed through GitHub Actions.

## D-009 — Minimal first shell
**Status:** Proposed. Start with launcher, task list/panel, clock, and safe session actions. Defer settings, wallpaper manager, and custom WM until the first prototype is tested.

## D-010 — Centralized Alpine APK packaging
**Status:** Accepted. Only dev-sutriadi/apkrepo owns APKBUILD recipes, package builds, signing, APKINDEX generation, and publication. Application repositories provide immutable source references and technical metadata; they do not maintain APKBUILD unless explicitly requested.
**Rationale:** A single packaging authority prevents divergent APKBUILD conventions, dependency declarations, package versions, and repository publication workflows.

## D-011 — Own Rust desktop in stages, replacing IceWM
**Status:** Accepted (requested by the project owner, 2026-12-24). The goal is a self-made Rust desktop with a classic Windows NT look that fully replaces IceWM. Stage 1 is a taskbar (`rdesk`) running on top of IceWM; the window manager follows after the taskbar is verified on a physical Pi 1. This supersedes the custom window manager restriction in D-006; IceWM remains the fallback until then.
**Update 2026-12-24:** the owner found the taskbar very light on the Pi 1, so stage 2 follows in 0.2.0: `rdesk --wm` manages windows in the same process, and the session falls back to IceWM if it fails.
**Source location:** `rdesk` lives in this repository, as README assigns desktop-shell development here.

## D-012 — DejaVu as the shared font family
**Status:** Accepted (project owner, 2026-12-24). Every graphical application uses the DejaVu family from the Alpine package `font-dejavu`: DejaVu Sans for the interface and DejaVu Sans Mono for editor and terminal text. `rdesk` uses DejaVu Sans Condensed to fit more on the taskbar. Applications load the installed files and do not bundle their own copy.
