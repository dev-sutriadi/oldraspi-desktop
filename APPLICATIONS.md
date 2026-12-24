# Applications

Inventory audited against public GitHub repositories and visible Releases/Actions state on **2026-12-24** (signatures of the public APKINDEX and of each APK verified). Release/build status is not proof of physical Raspberry Pi testing.

## Existing applications

| Application | Repository | Executable | Published APK version | CI/build evidence | Pi 1 physical test |
|---|---|---|---|---|---|
| Ruztpi Desktop | [oldraspi-desktop](https://github.com/dev-sutriadi/oldraspi-desktop) | `rdesk` | [v0.5.1](https://github.com/dev-sutriadi/oldraspi-desktop/releases/tag/v0.5.1) | APK `rdesk-0.5.1-r0` in the signed public index; built by apkrepo for Alpine 3.25 armhf | Not verified |
| Ruztpi File Manager | [oldraspi-fileman](https://github.com/dev-sutriadi/oldraspi-fileman) | `rfm` | [v0.7.0](https://github.com/dev-sutriadi/oldraspi-fileman/releases/tag/v0.7.0) | APK `rfm-0.7.0-r0` in the signed public index (Ruztpi look, auto-refresh, NT dialogs, Trash, archive browsing, zip support, archive icon, right-click menu, Open With, copy progress and conflict dialog, Indonesian interface via shared ruztpi-text); release v0.3.0 was built from the old main branch and is not packaged | Not verified |
| Ruztpi Calculator | [oldraspi-kalkulator](https://github.com/dev-sutriadi/oldraspi-kalkulator) | `rcalc` | [v0.4.0](https://github.com/dev-sutriadi/oldraspi-kalkulator/releases/tag/v0.4.0) | APK `rcalc-0.4.0-r0` in the signed public index; built by apkrepo for Alpine 3.25 armhf | Not verified |
| Ruztpi Control Panel | [oldraspi-cpanel](https://github.com/dev-sutriadi/oldraspi-cpanel) | `rcontrol` | [v0.2.0](https://github.com/dev-sutriadi/oldraspi-cpanel/releases/tag/v0.2.0) | APK `rcontrol-0.2.0-r0` in the signed public index; built by apkrepo for Alpine 3.25 armhf | Not verified |
| Ruztpi Terminal | [oldraspi-terminal](https://github.com/dev-sutriadi/oldraspi-terminal) | `rterm` | [v0.2.0](https://github.com/dev-sutriadi/oldraspi-terminal/releases/tag/v0.2.0) | APK `rterm-0.2.0-r0` in the signed public index; built by apkrepo for Alpine 3.25 armhf | Not verified |
| Ruztpi Text Editor | [oldraspi-text-editor](https://github.com/dev-sutriadi/oldraspi-text-editor) | `rpad` | [v0.5.0](https://github.com/dev-sutriadi/oldraspi-text-editor/releases/tag/v0.5.0) | APK `rpad-0.5.0-r0` in the signed public index; built by apkrepo for Alpine 3.25 armhf | Not verified |
| Ruztpi Picture Viewer | [oldraspi-picviewer](https://github.com/dev-sutriadi/oldraspi-picviewer) | `rpv` | [v0.3.0](https://github.com/dev-sutriadi/oldraspi-picviewer/releases/tag/v0.3.0) | APK `rpv-0.3.0-r0` in the signed public index; built by apkrepo for Alpine 3.25 armhf | Not verified |
| Ruztpi Paint | [oldraspi-paint](https://github.com/dev-sutriadi/oldraspi-paint) | `rpaint` | v0.1.0 | APK `rpaint-0.1.0-r0` in the signed public index; built by apkrepo for Alpine 3.25 armhf | Not verified |
| Ruztpi Browser | [oldraspi-browser-mini](https://github.com/dev-sutriadi/oldraspi-browser-mini) | `rbrowse` | [v0.3.0](https://github.com/dev-sutriadi/oldraspi-browser-mini/releases/tag/v0.3.0) | APK `rbrowse-0.3.0-r0` in the signed public index; exempt from the ARMv6 attribute check (ARMv7 assembly in `ring`, selected only after a run-time CPU check) | Not verified |
| Ruztpi Solitaire | [oldraspi-solitaire](https://github.com/dev-sutriadi/oldraspi-solitaire) | `rsol` | [v0.3.0](https://github.com/dev-sutriadi/oldraspi-solitaire/releases/tag/v0.3.0) | APK `rsol-0.3.0-r0` in the signed public index; built by apkrepo for Alpine 3.25 armhf | Not verified |
| Ruztpi Blocks | [oldraspi-blocks](https://github.com/dev-sutriadi/oldraspi-blocks) | `rblocks` | [v0.2.0](https://github.com/dev-sutriadi/oldraspi-blocks/releases/tag/v0.2.0) | APK `rblocks-0.2.0-r0` in the signed public index; replaces `rtetris` | Not verified |
| Ruztpi Marberry | [oldraspi-marberry](https://github.com/dev-sutriadi/oldraspi-marberry) | `rmberry` | [v0.4.0](https://github.com/dev-sutriadi/oldraspi-marberry/releases/tag/v0.4.0) | APK `rmberry-0.4.0-r0` in the signed public index; built by apkrepo for Alpine 3.25 armhf | Not verified |
| Ruztpi APK Manager | [oldraspi-apkman](https://github.com/dev-sutriadi/oldraspi-apkman) | `rapk` | v0.1.0 | APK `rapk-0.1.0-r0` in the public index (checked 2026-12-24) | Not verified |
| Ruztpi Task Manager | [oldraspi-taskman](https://github.com/dev-sutriadi/oldraspi-taskman) | `rtask` | v0.1.0 | APK `rtask-0.1.0-r1` in the public index (checked 2026-12-24) | Not verified |
| Ruztpi Clock | [oldraspi-clock](https://github.com/dev-sutriadi/oldraspi-clock) | `rclock` | v0.1.0 | APK `rclock-0.1.0-r0` in the public index (checked 2026-12-24) | Not verified |
| Ruztpi Player | [oldraspi-mediaplayer](https://github.com/dev-sutriadi/oldraspi-mediaplayer) | `rplay` | v0.1.0 | APK in the public index (checked 2026-12-24) | Not verified |
| Ruztpi Disk | [oldraspi-diskman](https://github.com/dev-sutriadi/oldraspi-diskman) | `rdisk` | v0.1.0 | APK in the public index (checked 2026-12-24) | Not verified |
| Ruztpi PDF | [oldraspi-pdfapp](https://github.com/dev-sutriadi/oldraspi-pdfapp) | `rpdf` | v0.1.0 | APK `rpdf-0.1.0-r0` in the public index (checked 2026-12-24); needs `mupdf-tools`; tested in ARM1176 emulation | Not verified |

## Status vocabulary

- **Planned:** no implementation.
- **In development:** implementation is changing.
- **Build verified:** CI or a documented local build succeeds for the intended target.
- **Device tested:** the stated release has been executed on actual Raspberry Pi hardware.
- **Integrated:** desktop discovery, launch, window behavior, and exit have been tested.
- **Blocked:** a reproducible issue prevents progress.

Build-verified does not mean device-tested. No physical Pi 1 test evidence was confirmed for the applications in this audit.

## Audit notes

1. Product names are "Ruztpi ..."; repository, command and package names are unchanged, except Blocks (`rtetris`/`rtris` became `rblocks`).
2. Browser's default branch is `claude/project-thread-q23unj`, not `main`.
3. Marberry's executable and command must remain `rmberry`.
4. CI success and published packages do not validate rendering, input, memory use or stability on physical Pi 1 hardware.

## Suggested integration order

Subject to real-device testing:

1. RFM and RPad: foundational file management and text editing.
2. Calculator and Picture Viewer: small desktop utilities.
3. Solitaire and Marberry: optional games.
4. Browser Mini: optional and comparatively complex; direct mode does not execute JavaScript, and proxy mode uses an external Cloudflare Worker component.

Before integration, inspect each desktop entry and verify executable path, icon, categories, terminal flag, and file-opening arguments. Do not assume a release desktop entry is installed by an APK package.
