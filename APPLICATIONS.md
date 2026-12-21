# Application Inventory

Last repository inventory audit: 2026-12-21 (GitHub public repository and Release metadata).

This inventory covers the application repositories under dev-sutriadi that belong to or are relevant to the Raspi + Alpine + Rust App project. A published ARMv6 asset is evidence of a release artifact, not proof that it has been executed successfully on physical Raspberry Pi 1 hardware.

## Applications

| Application | Command | Repository | Latest published release | Role | Inventory status |
|---|---|---|---|---|
| File Manager | `rfm` | https://github.com/dev-sutriadi/oldraspi-fileman | v0.1.0-preview.80 | File browsing and file operations | ARMv6 release asset published; physical-device validation not recorded. Filesystem safety refactor and archive support remain follow-up work. |
| Text Editor | `rpad` | https://github.com/dev-sutriadi/oldraspi-text-editor | v0.3.0 | Text/source editing | ARMv6 release asset published; physical-device validation not recorded. |
| Calculator | `rpi-calculator` (verify installed command) | https://github.com/dev-sutriadi/oldraspi-kalkulator | v0.2.0-rc.1 | Calculator | ARMv6 release asset published; physical-device validation not recorded. Recheck the earlier dynamic-loading concern on target. |
| Picture Viewer | `rpv` | https://github.com/dev-sutriadi/oldraspi-picviewer | v0.1.0-beta.1 | Image viewing | ARMv6 release asset published; physical-device validation not recorded. |
| Solitaire | `rsol` | https://github.com/dev-sutriadi/oldraspi-solitaire | nightly | Card game | ARMv6 and x86_64 release assets published; physical-device validation not recorded. |
| Tetris | `rtris` | https://github.com/dev-sutriadi/oldraspi-tetris | v0.1.0-alpha.2 | Puzzle game | Migrated to `rtris` binary, `rtris.desktop` (`Exec=rtris`), `rtris-armv6-musl`, `rtris-x86_64-musl`, and `SHA256SUMS`; CI passed (`Tag_CPU_arch: v6`, QEMU `--version`). An APKBUILD exists on apkrepo branch repo as package rtetris (0.1.0_alpha1), but it installs rtetris, conflicting with the project command requirement rtris; central recipe correction is required. Public APKINDEX publication and physical-device validation remain unverified. |
| Marberry | `rmberry` | https://github.com/dev-sutriadi/oldraspi-marberry | v0.1.0-beta.13 | Retro platform game | ARMv6 release published with `rmberry` binary and `rmberry.desktop` (Exec=rmberry); CI passed. An APKBUILD exists on apkrepo branch repo as package rmberry (0.1.0_beta17). Public APKINDEX publication and physical-device validation remain unverified. |
| Browser Mini | `rbrowse` | https://github.com/dev-sutriadi/oldraspi-browser-mini | nightly | Lightweight browser | ARMv6 release asset and proxy-worker archive published; physical-device validation not recorded. Default branch is currently claude/project-thread-q23unj; review branch strategy before treating it as a stable mainline project. |

## Supporting repositories

| Repository | Responsibility | Status |
|---|---|---|
| https://github.com/dev-sutriadi/oldraspi-desktop | Desktop architecture, roadmap, integration contract, and future shell | Documentation repository; no published release found in this audit. |
| https://github.com/dev-sutriadi/apkrepo | Alpine APK packaging and public repository publication | Packaging/distribution infrastructure, not a user application. Verify public APKINDEX and package installation independently from GitHub Actions build results. |

## Planned desktop components

| Component | Status | Notes |
|---|---|---|
| Terminal | Not selected | Evaluate existing lightweight Alpine/X11 terminal options before writing a replacement. |
| Desktop launcher / shell | Planned | Follow the roadmap; start with .desktop discovery and launching rather than replacing the window manager. |
| Panel / task list / clock | Planned | Later shell milestones. |
| Settings | Not created | Later phase; keep scope minimal. |

## Central APK repository snapshot

Inspected on 2026-12-21. The apkrepo repo branch currently contains recipes for rfm, rpad, rsol, rmberry, rpv, and rtetris. The apkrepo main README currently lists only rfm, rpad, rsol, and rmberry; its package documentation therefore does not yet match all recipes in the repo branch.

This is a source-control snapshot, not proof that all six packages are present in the live signed APKINDEX. Public package/index verification must be recorded separately. Tetris also has a command-name conflict: project convention is rtris, while the current central recipe names the package/installed command rtetris. Do not silently change the application command; resolve the recipe centrally.

See docs/apkrepo-integration.md for the ownership rules and exact workflow.

## Status vocabulary

- Planned: no implementation.
- In development: implementation is changing.
- Release published: a GitHub Release and its assets are visible.
- Build verified: the intended target build succeeded in a reproducible workflow.
- Device tested: the stated release was executed on actual Raspberry Pi hardware; record model, OS, date, and observations.
- Integrated: launcher discovery, launch, window behavior, and exit were tested within the desktop session.
- Blocked: a reproducible issue prevents progress.

A release asset or successful CI build does not imply device-tested or integrated status.

## Audit fields to maintain

For every application, record default branch, latest commit/tag, release assets, workflow result, target triple, ARM/ABI/libc assumptions, dynamic dependencies, install paths, desktop entry, CLI arguments, APK package/version and public APKINDEX status, device test date/environment, startup time, RSS observations, and known issues.

## Integration expectations

Graphical applications should install a desktop entry with accurate Name, Exec, and Type fields plus optional Icon/Categories; use stable executable names; provide useful errors; avoid root for normal use; and document runtime dependencies. Build-verified, device-tested, and integrated are separate states.
