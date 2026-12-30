# Applications

Inventory synchronized with repository releases and project-owner test feedback on **2026-12-27**. Public APKINDEX/package evidence below was last refreshed on **2026-12-25**; signatures were not re-verified during this documentation update. Release/build status is not proof of physical Raspberry Pi testing.

## Existing applications

| Application | Repository | Executable | Published APK version | CI/build evidence | Pi 1 physical test |
|---|---|---|---|---|---|
| Ruztpi Desktop | [oldraspi-desktop](https://github.com/dev-sutriadi/oldraspi-desktop) | `rdesk` | [v0.6.0](https://github.com/dev-sutriadi/oldraspi-desktop/releases/tag/v0.6.0) | APK `rdesk-0.6.0-r0` in the public index (checked 2026-12-25); latest source release [v0.12.0](https://github.com/dev-sutriadi/oldraspi-desktop/releases/tag/v0.12.0), ARMv6 binary + SHA256 | Physical Pi 1: releases through **v0.11.0** tried and reported working well by owner; **v0.12.0 not yet tested** |
| Ruztpi File Manager | [oldraspi-fileman](https://github.com/dev-sutriadi/oldraspi-fileman) | `rfm` | [v0.14.0](https://github.com/dev-sutriadi/oldraspi-fileman/releases/tag/v0.14.0) | APK `rfm-0.14.0-r0` in the signed public index (Ruztpi look, auto-refresh, NT dialogs, Trash, archive browsing, zip support, archive icon, right-click menu, Open With, copy progress and conflict dialog, Indonesian interface via shared ruztpi-text, file search (Ctrl+F), symlinks shown by their target, executables run, text fields with Home/End/arrows, selection and clipboard via shared ruztpi-field, inline rename in the list, Arabic file names, archives: 7z, rar, iso, tar.zst and more, create .7z and .tar.zst); release v0.3.0 was built from the old main branch and is not packaged | Not verified |
| Ruztpi Calculator | [oldraspi-kalkulator](https://github.com/dev-sutriadi/oldraspi-kalkulator) | `rcalc` | [v0.5.0](https://github.com/dev-sutriadi/oldraspi-kalkulator/releases) | APK `rcalc-0.5.0-r0` in the public index (checked 2026-12-25) | Not verified |
| Ruztpi Control Panel | [oldraspi-cpanel](https://github.com/dev-sutriadi/oldraspi-cpanel) | `rcontrol` | [v0.5.0](https://github.com/dev-sutriadi/oldraspi-cpanel/releases) | APK `rcontrol-0.5.0-r0` in the public index (checked 2026-12-25) | Not verified |
| Ruztpi Terminal | [oldraspi-terminal](https://github.com/dev-sutriadi/oldraspi-terminal) | `rterm` | [v0.2.0](https://github.com/dev-sutriadi/oldraspi-terminal/releases/tag/v0.2.0) | APK `rterm-0.2.0-r0` in the signed public index; built by apkrepo for Alpine 3.25 armhf | Not verified |
| Ruztpi Text Editor | [oldraspi-text-editor](https://github.com/dev-sutriadi/oldraspi-text-editor) | `rpad` | [v0.12.0](https://github.com/dev-sutriadi/oldraspi-text-editor/releases/tag/v0.12.0) | APK `rpad-0.12.0-r0` in the public index (checked 2026-12-30) | Not verified |
| Ruztpi Picture Viewer | [oldraspi-picviewer](https://github.com/dev-sutriadi/oldraspi-picviewer) | `rpv` | [v0.4.1](https://github.com/dev-sutriadi/oldraspi-picviewer/releases) | APK `rpv-0.4.1-r0` in the public index (checked 2026-12-25) | Not verified |
| Ruztpi Drawen | [oldraspi-drawen](https://github.com/dev-sutriadi/oldraspi-drawen) | `rdrawen` | [0.1.0-r0](https://apkrepo.sutriadi.com/v3.25/main/armhf/rdrawen-0.1.0-r0.apk) | [Release v0.1.0](https://github.com/dev-sutriadi/oldraspi-drawen/releases/tag/v0.1.0), [ARMv6 CI](https://github.com/dev-sutriadi/oldraspi-drawen/actions/runs/52210631821), [APK workflow](https://github.com/dev-sutriadi/apkrepo/actions/runs/52210861632). Public index and APK signatures verified 2026-12-28. X11 mouse and save/export tested under ARM1176 QEMU. Desktop entry and rdesk ARGB icon packaged. | Pi 1 and physical pen pressure unverified |
| Ruztpi Paint | [oldraspi-paint](https://github.com/dev-sutriadi/oldraspi-paint) | `rpaint` | [v0.5.1](https://github.com/dev-sutriadi/oldraspi-paint/releases) | APK `rpaint-0.5.1-r0` in the public index (checked 2026-12-25); also takes screenshots | Not verified |
| Ruztpi Browser | [oldraspi-browser-mini](https://github.com/dev-sutriadi/oldraspi-browser-mini) | `rbrowse` | [0.9.0-r0](https://apkrepo.sutriadi.com/v3.25/main/armhf/rbrowse-0.9.0-r0.apk) | [APK build and publication](https://github.com/dev-sutriadi/apkrepo/actions/runs/52208265179) from [v0.9.0](https://github.com/dev-sutriadi/oldraspi-browser-mini/releases/tag/v0.9.0) with Mini (RBML Lite). Verified public APKINDEX and APK signatures on 2026-12-28. QEMU ARM1176 ran the installed binary after upgrade from 0.8.0-r0. The BusyBox trigger failed under user emulation, so the clean rerun used `--no-scripts`. ARM attribute exception for runtime-selected `ring` assembly still applies. | v0.9.0 unverified |
| Ruztpi Solitaire | [oldraspi-solitaire](https://github.com/dev-sutriadi/oldraspi-solitaire) | `rsol` | [v0.3.0](https://github.com/dev-sutriadi/oldraspi-solitaire/releases/tag/v0.3.0) | APK `rsol-0.3.0-r0` in the signed public index; built by apkrepo for Alpine 3.25 armhf | Not verified |
| Ruztpi Blocks | [oldraspi-blocks](https://github.com/dev-sutriadi/oldraspi-blocks) | `rblocks` | [v0.2.0](https://github.com/dev-sutriadi/oldraspi-blocks/releases/tag/v0.2.0) | APK `rblocks-0.2.0-r1` in the signed public index; replaces `rtetris` | Not verified |
| Ruztpi Marberry | [oldraspi-marberry](https://github.com/dev-sutriadi/oldraspi-marberry) | `rmberry` | [v0.4.0](https://github.com/dev-sutriadi/oldraspi-marberry/releases/tag/v0.4.0) | APK `rmberry-0.4.0-r0` in the signed public index; built by apkrepo for Alpine 3.25 armhf | Not verified |
| Ruztpi APK Manager | [oldraspi-apkman](https://github.com/dev-sutriadi/oldraspi-apkman) | `rapk` | [v0.2.1](https://github.com/dev-sutriadi/oldraspi-apkman/releases) | APK `rapk-0.2.1-r0` in the public index (checked 2026-12-25) | Not verified |
| Ruztpi Task Manager | [oldraspi-taskman](https://github.com/dev-sutriadi/oldraspi-taskman) | `rtask` | v0.1.0 | APK `rtask-0.1.0-r1` in the public index (checked 2026-12-24) | Not verified |
| Ruztpi Clock | [oldraspi-clock](https://github.com/dev-sutriadi/oldraspi-clock) | `rclock` | [v0.2.0](https://github.com/dev-sutriadi/oldraspi-clock/releases) | APK `rclock-0.2.0-r0` in the public index (checked 2026-12-25) | Not verified |
| Ruztpi Player | [oldraspi-mediaplayer](https://github.com/dev-sutriadi/oldraspi-mediaplayer) | `rplay` | [v0.3.1](https://github.com/dev-sutriadi/oldraspi-mediaplayer/releases) | APK `rplay-0.3.1-r0` in the public index (checked 2026-12-25) | Not verified |
| Ruztpi Disk | [oldraspi-diskman](https://github.com/dev-sutriadi/oldraspi-diskman) | `rdisk` | [v0.2.0](https://github.com/dev-sutriadi/oldraspi-diskman/releases) | APK `rdisk-0.2.0-r0` in the public index (checked 2026-12-25); mounts, partitions and formats USB drives | Not verified |
| Ruztpi PDF | [oldraspi-pdfapp](https://github.com/dev-sutriadi/oldraspi-pdfapp) | `rpdf` | [v0.2.1](https://github.com/dev-sutriadi/oldraspi-pdfapp/releases) | APK `rpdf-0.2.1-r0` in the public index (checked 2026-12-25); needs `mupdf-tools` | Not verified |
| Ruztpi WordCraft | [wordcraft-lite](https://github.com/isutriadi/wordcraft-lite) | `ruztpi-wordcraft` | [v0.15.0](https://github.com/isutriadi/wordcraft-lite/releases) | APK `ruztpi-wordcraft-0.15.0-r0` in the public index (checked 2026-12-25); packages the release binary | Not verified |
| Ruztpi GridCraft | [gridcraft-lite](https://github.com/isutriadi/gridcraft-lite) | `ruztpi-gridcraft` | [v0.2.0](https://github.com/isutriadi/gridcraft-lite/releases) | APK `ruztpi-gridcraft-0.2.0-r0` in the public index (checked 2026-12-25); packages the release binary | Not verified |
| Ruztpi Education | [oldraspi-education](https://github.com/dev-sutriadi/oldraspi-education) | `ruztpi-education` | [0.1.0-r0](https://apkrepo.sutriadi.com/v3.25/main/armhf/ruztpi-education-0.1.0-r0.apk) | [Release v0.1.0](https://github.com/dev-sutriadi/oldraspi-education/releases/tag/v0.1.0), [X11 and ARMv6 QEMU tests](https://github.com/dev-sutriadi/oldraspi-education/actions/runs/52117191196). Verified public [index](https://apkrepo.sutriadi.com/v3.25/main/armhf/APKINDEX.tar.gz) and APK signatures on 2026-12-27. One Education entry, rdesk ARGB and XPM icons packaged. Desktop launch pending. | Not verified |

## Status vocabulary

- **Planned:** no implementation.
- **In development:** implementation is changing.
- **Build verified:** CI or a documented local build succeeds for the intended target.
- **Device tested:** the stated release has been executed on actual Raspberry Pi hardware.
- **Integrated:** desktop discovery, launch, window behavior, and exit have been tested.
- **Blocked:** a reproducible issue prevents progress.

Build-verified does not mean device-tested. The `rdesk` physical-test status above is based on the project owner's direct report; other application rows remain unverified unless explicitly stated. The v0.12.0 release is not yet validated on the physical Pi 1.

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
4. Ruztpi Browser supports optional lightweight JavaScript in direct mode. Mini requires an updated Cloudflare Worker and ACCESS_KEY. It defers images and disables site CSS, JavaScript and Browser Run.

Before integration, inspect each desktop entry and verify executable path, icon, categories, terminal flag, and file-opening arguments. Do not assume a release desktop entry is installed by an APK package.
