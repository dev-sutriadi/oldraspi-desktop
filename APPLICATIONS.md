# Applications

Inventory audited against public GitHub repositories and visible Releases/Actions state on **2026-12-21**. Release/build status is not proof of physical Raspberry Pi testing.

## Existing applications

| Application | Repository | Executable | Latest visible release | CI/build evidence | Pi 1 physical test |
|---|---|---|---|---|---|
| File Manager (RFM) | [oldraspi-fileman](https://github.com/dev-sutriadi/oldraspi-fileman) | `rfm` | [v0.1.0-preview.80](https://github.com/dev-sutriadi/oldraspi-fileman/releases/tag/v0.1.0-preview.80) | ARMv6 workflow succeeded on `refactor/architecture-v2`; release includes ARMv6 musl binary, desktop entry, SHA256SUMS | Not verified |
| Text Editor (RPad) | [oldraspi-text-editor](https://github.com/dev-sutriadi/oldraspi-text-editor) | `rpad` | [v0.3.0](https://github.com/dev-sutriadi/oldraspi-text-editor/releases/tag/v0.3.0) | ARMv6 workflow succeeded; release includes ARMv6 musl binary, desktop entry, SHA256SUMS | Not verified |
| Calculator | [oldraspi-kalkulator](https://github.com/dev-sutriadi/oldraspi-kalkulator) | `rpi-calculator` | [v0.2.0-rc.1](https://github.com/dev-sutriadi/oldraspi-kalkulator/releases/tag/v0.2.0-rc.1) | Build and Release workflows succeeded; release includes ARMv6 musl tarball and SHA-256 file | Not verified; previous dynamic-loading issue requires device retest |
| Picture Viewer | [oldraspi-picviewer](https://github.com/dev-sutriadi/oldraspi-picviewer) | `oldraspi-picture-viewer` | [v0.1.0-beta.1](https://github.com/dev-sutriadi/oldraspi-picviewer/releases/tag/v0.1.0-beta.1) | Build and Release workflows succeeded; release includes ARMv6 musl tarball and SHA-256 file | Not verified |
| Browser Mini | [oldraspi-browser-mini](https://github.com/dev-sutriadi/oldraspi-browser-mini) | `rbrowse` | [nightly](https://github.com/dev-sutriadi/oldraspi-browser-mini/releases/tag/nightly) | Build workflow succeeded; ARMv6 musl binary, optional Cloudflare Worker archive, desktop entry, SHA256SUMS | Not verified |
| Solitaire | [oldraspi-solitaire](https://github.com/dev-sutriadi/oldraspi-solitaire) | `rsol` | [nightly](https://github.com/dev-sutriadi/oldraspi-solitaire/releases/tag/nightly) | Build workflow succeeded; ARMv6 and x86_64 binaries, desktop entry, SHA256SUMS | Not verified; README measurements are QEMU/Xvfb, not physical Pi |
| Marberry | [oldraspi-marberry](https://github.com/dev-sutriadi/oldraspi-marberry) | `rmberry` | [v0.1.0-beta.9](https://github.com/dev-sutriadi/oldraspi-marberry/releases/tag/v0.1.0-beta.9) | ARMv6 Alpine musl beta asset and SHA-256 file published; latest observed workflow was still in progress after a preceding failure | Not verified; QEMU ARM1176 checks do not validate physical X11 |

## Planned / not yet selected

| Component | Status |
|---|---|
| Terminal emulator | No repository selected; evaluate existing lightweight Alpine/X11 options first |
| Desktop Settings | Not implemented; later roadmap phase |
| Desktop Shell | Design documented in this repository; implementation not started |

## Status vocabulary

- **Planned:** no implementation.
- **In development:** implementation is changing.
- **Build verified:** CI or a documented local build succeeds for the intended target.
- **Device tested:** the stated release has been executed on actual Raspberry Pi hardware.
- **Integrated:** desktop discovery, launch, window behavior, and exit have been tested.
- **Blocked:** a reproducible issue prevents progress.

Build-verified does not mean device-tested or integrated. No physical Pi 1 test evidence was confirmed for the applications in this audit.

## Audit notes

1. Actual repository names are used above. The file manager repository is `oldraspi-fileman`; the calculator repository is `oldraspi-kalkulator`.
2. Browser Mini's default branch is `claude/project-thread-q23unj`, not `main`. Verify that this is intentional before changing its workflow or integrating it.
3. File Manager's latest observed successful ARMv6 workflow was on `refactor/architecture-v2`, while the repository default branch is `main`. Confirm that its release tag points to the intended reviewed commit.
4. Calculator v0.2.0-rc.1 is newer than its v0.1.x releases and its visible workflow runs succeeded, but the previous dynamic-loading issue still needs device-side retesting.
5. Marberry's executable and command must remain `rmberry`, not `marberry`.
6. Browser Mini and Solitaire currently expose nightly releases rather than a numbered stable release in the latest visible release listing.
7. CI success, QEMU checks, and published assets do not validate X11 rendering, keyboard/mouse input, memory use, or stability on physical Pi 1 hardware.
8. The Marberry README's example tag still says `v0.1.0-beta.22`, while the latest visible release is `v0.1.0-beta.9`. Refresh the example to avoid a broken download command. The latest observed Build and Release runs both failed, so investigate the workflow before treating beta.9 as the current build baseline.
9. The apkrepo README declares package entries for `rfm`, `rpad`, `rsol`, and `rmberry`. This audit did not independently verify the live signed APKINDEX and downloadable APK files, so this is repository documentation evidence only—not confirmation that those packages are currently installable from the public repository.

## Suggested integration order

Subject to real-device testing:

1. RFM and RPad: foundational file management and text editing.
2. Calculator and Picture Viewer: small desktop utilities.
3. Solitaire and Marberry: optional games.
4. Browser Mini: optional and comparatively complex; direct mode does not execute JavaScript, and proxy mode uses an external Cloudflare Worker component.

Before integration, inspect each desktop entry and verify executable path, icon, categories, terminal flag, and file-opening arguments. Do not assume a release desktop entry is installed by an APK package.
