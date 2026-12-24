# Applications

Inventory audited against public GitHub repositories and visible Releases/Actions state on **2026-12-22**. Release/build status is not proof of physical Raspberry Pi testing.

## Existing applications

| Application | Repository | Executable | Latest visible release | CI/build evidence | Pi 1 physical test |
|---|---|---|---|---|---|
| File Manager (RFM) | [oldraspi-fileman](https://github.com/dev-sutriadi/oldraspi-fileman) | `rfm` | [v0.2.0](https://github.com/dev-sutriadi/oldraspi-fileman/releases/tag/v0.2.0) (tag and release created by Actions) | ARMv6 build and ELF verification succeeded (static musl, CPU v6, no ARMv7 instructions); 34 host tests passed. v0.2.0: classic Windows NT 4 Explorer look (menus, toolbar, Address bar, folder tree, details list, dialogs); keeps TAR/TAR.GZ archives, permanent delete with confirmation, new file, `rpad`/`rpv`/`xdg-open` associations; 16/24/32 bpp displays. QEMU `-cpu arm1176` launch checked (idle RSS of the QEMU process 36.0 MB, 5,000 files 36.5 MB; includes emulator overhead). Xvfb 16 bpp and 24 bpp screenshots checked. APK `rfm-0.2.0-r0` present in the public signed APKINDEX (apkrepo.sutriadi.com, signature verified and APK downloaded, checked 2026-12-24); the APK binary is dynamic against Alpine musl, ELF CPU v6KZ, no ARMv7 instructions. Release assets: ARMv6 musl binary, desktop entry, SHA256SUMS | Not verified; v0.2.0 needs Pi 1 test (rendering speed, APK install/upgrade, launch from the desktop) |
| Text Editor (RPad) | [oldraspi-text-editor](https://github.com/dev-sutriadi/oldraspi-text-editor) | `rpad` | [v0.5.0](https://github.com/dev-sutriadi/oldraspi-text-editor/releases/tag/v0.5.0) | ARMv6 workflow succeeded (x86_64 tests, ARMv6 build, ARMv6 CPU verification); release includes ARMv6 musl binary, desktop entry, SHA256SUMS. v0.3.3: menu, tabs, status bar, prompts and file dialog use DejaVu Sans; editor text stays DejaVu Sans Mono. Xvfb 16 bpp screenshots and QEMU arm1176 launch checked. APK `rpad-0.3.3-r0` present in public signed APKINDEX (apkrepo.sutriadi.com, checked 2026-12-23). v0.5.0: files opened while rpad is running become new tabs in that window (X11 selection hand-off, `-n` for a new window); checked in Xvfb + IceWM and under QEMU arm1176. apkrepo recipe is at 0.5.0; public APKINDEX still listed 0.3.3-r0 on 2026-12-24 while the Pages build was queued | v0.3.0 functional tests reported passed; v0.5.0 awaits physical Pi 1 test |
| Calculator | [oldraspi-kalkulator](https://github.com/dev-sutriadi/oldraspi-kalkulator) | `rpi-calculator` | [v0.2.0-rc.1](https://github.com/dev-sutriadi/oldraspi-kalkulator/releases/tag/v0.2.0-rc.1) | Build and Release workflows succeeded; release includes ARMv6 musl tarball and SHA-256 file | Not verified; previous dynamic-loading issue requires device retest |
| Picture Viewer (RPV) | [oldraspi-picviewer](https://github.com/dev-sutriadi/oldraspi-picviewer) | `rpv` (planned APK command); `oldraspi-picture-viewer` (upstream binary) | [v0.1.0-beta.10](https://github.com/dev-sutriadi/oldraspi-picviewer/releases/tag/v0.1.0-beta.10) | ARMv6 hard-float musl build and ELF verification succeeded; replaced minifb with x11rb backend matching RFM's X11 approach; release includes ARMv6 musl tarball and SHA-256 file | Not verified; X11 window creation and RFM invocation need Pi 1 test |
| Browser Mini | [oldraspi-browser-mini](https://github.com/dev-sutriadi/oldraspi-browser-mini) | `rbrowse` | [nightly](https://github.com/dev-sutriadi/oldraspi-browser-mini/releases/tag/nightly) | Build workflow succeeded; ARMv6 musl binary, optional Cloudflare Worker archive, desktop entry, SHA256SUMS | Not verified |
| Solitaire | [oldraspi-solitaire](https://github.com/dev-sutriadi/oldraspi-solitaire) | `rsol` | [nightly](https://github.com/dev-sutriadi/oldraspi-solitaire/releases/tag/nightly) | Build workflow succeeded; ARMv6 and x86_64 binaries, desktop entry, SHA256SUMS | Not verified; README measurements are QEMU/Xvfb, not physical Pi |
| Marberry | [oldraspi-marberry](https://github.com/dev-sutriadi/oldraspi-marberry) | `rmberry` | [v0.1.0-beta.32](https://github.com/dev-sutriadi/oldraspi-marberry/releases/tag/v0.1.0-beta.32) | Alpine 3.25 ARMv6/armhf build; ELF reports CPU v6KZ, VFPv2, Thumb-1; `qemu-arm-static -cpu arm1176` self-test passed; release includes binary archive and SHA-256; `rmberry-0.1.0_beta32-r0.apk` built, signed APKINDEX updated, and Pages deployment succeeded | Not verified; QEMU validates startup/ABI, not physical X11 rendering |

## Planned / not yet selected

| Component | Status |
|---|---|
| Terminal emulator | No repository selected; evaluate existing lightweight Alpine/X11 options first |
| Desktop Settings | Not implemented; later roadmap phase |
| Desktop Shell (`rdesk`) | Taskbar (APK `rdesk` 0.1.0, used on the owner's Pi 1) and, from 0.2.0, a window manager (`rdesk --wm`; QEMU-tested, no physical Pi 1 test yet). See [docs/rdesk.md](docs/rdesk.md) |

## Status vocabulary

- **Planned:** no implementation.
- **In development:** implementation is changing.
- **Build verified:** CI or a documented local build succeeds for the intended target.
- **Device tested:** the stated release has been executed on actual Raspberry Pi hardware.
- **Integrated:** desktop discovery, launch, window behavior, and exit have been tested.
- **Blocked:** a reproducible issue prevents progress.

Build-verified does not mean device-tested. No physical Pi 1 test evidence was confirmed for the applications in this audit.

## Audit notes

1. Actual repository names are used above. The file manager repository is `oldraspi-fileman`; the calculator repository is `oldraspi-kalkulator`.
2. Browser Mini's default branch is `claude/project-thread-q23unj`, not `main`. Verify that this is intentional before changing its workflow or integrating it.
3. File Manager's latest preview release is v0.1.0-preview.95, built from commit `c8f8ea6469170aed024d99e3422b046353bf72c7`; PR #1 remains open and unmerged. Trash restore UI and physical Pi 1 validation remain pending.
4. Calculator v0.2.0-rc.1 is newer than its v0.1.x releases and its visible workflow runs succeeded, but the previous dynamic-loading issue still needs device-side retesting.
5. Marberry's executable and command must remain `rmberry`, not `marberry`.
6. Browser Mini and Solitaire currently expose nightly releases rather than a numbered stable release in the latest visible release listing.
7. CI success, QEMU checks, and published assets do not validate X11 rendering, keyboard/mouse input, memory use, or stability on physical Pi 1 hardware.
8. Marberry README now resolves the latest GitHub Release tag dynamically, so the install instructions do not become stale after a new beta.
9. Marberry's APK package is independently verified for Alpine 3.25 armhf: the successful apkrepo workflow built `rmberry-0.1.0_beta32-r0.apk`, regenerated and signed `APKINDEX.tar.gz`, and completed the GitHub Pages deployment. This verifies the publication pipeline; installation on the physical Pi still needs user-side confirmation.
10. The apkrepo recipes now target RFM preview.95 (`rfm-0.1.0_git20261222-r3`) and RPad v0.3.3 (`rpad-0.3.3-r0`). RPad 0.3.3 is verified in the public signed APKINDEX; treat other package versions as published only after their workflow succeeds and the index is checked.

## Suggested integration order

Subject to real-device testing:

1. RFM and RPad: foundational file management and text editing.
2. Calculator and Picture Viewer: small desktop utilities.
3. Solitaire and Marberry: optional games.
4. Browser Mini: optional and comparatively complex; direct mode does not execute JavaScript, and proxy mode uses an external Cloudflare Worker component.

Before integration, inspect each desktop entry and verify executable path, icon, categories, terminal flag, and file-opening arguments. Do not assume a release desktop entry is installed by an APK package.
