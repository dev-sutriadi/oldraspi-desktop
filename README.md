# OldRaspi Desktop

A lightweight desktop environment and native application ecosystem for the original Raspberry Pi generation, especially Raspberry Pi 1 (ARMv6) running Alpine Linux.

Bila ada dua tata letak keyboard (diatur di Control Panel), taskbar menampilkan bahasa yang aktif (mis. US atau AR) di sebelah jam. Klik untuk berpindah, klik kanan untuk memilih; Alt+Shift tetap bekerja. Jam mengikuti format 12 atau 24 jam dari Format regional.

## Goals
- Make Raspberry Pi 1 useful as a small Linux desktop without a heavyweight desktop environment.
- Integrate existing OldRaspi applications while keeping their repositories and release cycles independent.
- Prefer Rust for new native components and suitable ports.
- Minimize memory use, CPU load, startup time, background services, and dependencies.
- Treat real-device testing as the authority for compatibility.
- Publish every testable application build as a GitHub Release and distribute it through the central Alpine APK repository as soon as its package is published and verified.

## Menjalankan sebagai root

Di menu Start, klik kanan sebuah program lalu pilih **Jalankan sebagai root**. Di dialog **Jalankan**, centang
**Jalankan sebagai root (administrator)**. Aplikasi lain memakai `rdesk --as-root PROGRAM [ARGUMEN]`.
Kata sandi pengguna (anggota `wheel`) ditanyakan setiap kali dan hanya dikirim ke masukan standar `sudo`.
Program berjalan dengan `HOME=/root` di layar yang sama.

## Initial target
The reported target is Raspberry Pi 1 / ARMv6, Alpine Linux 3.25, armhf packages, and X11. The reported kernel is 6.18.68-0-rpi. These are target details, not proof that every component has been tested on that exact setup. See TESTING.md.

## Repository responsibilities
This is the umbrella repository for architecture, roadmap, integration contracts, design rules, testing procedures, decisions, and desktop-shell development. Individual applications retain their own source repositories, CI, tags, and GitHub Releases.

Alpine package recipes and repository publication are centrally managed in [dev-sutriadi/apkrepo](https://github.com/dev-sutriadi/apkrepo). Application repositories must not create or maintain APKBUILD files independently unless explicitly requested. They must provide release/source metadata and runtime/build dependency information to the central packaging maintainer.

## Distribution policy
1. Every build suitable for testing must be published as a GitHub Release, including preview, nightly, alpha, beta, release-candidate, and stable builds.
2. Create and push release tags through the application's GitHub Actions workflow, not local Git commands.
3. Attach the ARMv6-compatible binary, SHA-256 checksum, changelog, and copy-paste usage/test instructions.
4. The central apkrepo maintainer updates APKBUILD, builds/signs packages, publishes the APK index, and verifies public availability.
5. Package versions must increase monotonically so apk upgrade can deliver updates.
6. Do not claim APK availability until the public package and signed APKINDEX have been verified.

See [docs/apkrepo-integration.md](docs/apkrepo-integration.md) for the cross-project contract.

## Documentation
- ROADMAP.md — phased plan and exit criteria
- ARCHITECTURE.md — system layers and technology direction
- APPLICATIONS.md — application inventory and validation state
- DESIGN.md — UI/UX principles
- BUILD.md — ARMv6 build and release policy
- TESTING.md — hardware test procedure
- DECISIONS.md — architecture decision log
- TODO.md — cross-project task list
- docs/rdesk.md — the taskbar: features, install, settings, test status
- docs/desktop-shell.md — shell scope
- docs/window-management.md — window manager strategy
- docs/application-integration.md — application integration contract
- docs/apkrepo-integration.md — central APK distribution contract
- docs/performance.md — measurement policy

## Current status (2026-12-27)
The project has moved beyond foundation planning: `rdesk` is implemented and has published ARMv6 releases through `v0.12.0`. According to the project owner, all `rdesk` releases before the latest one have been tried on the physical Raspberry Pi 1 and worked well; `v0.12.0` is the current release and has **not yet been tested** on the device. The `v0.12.0` CI/QEMU success is not a substitute for that test. Other applications have separate validation states; see [APPLICATIONS.md](APPLICATIONS.md).

## Working rules
1. Inspect related project work and current repository instructions before creating a new component.
2. Record significant architecture changes in DECISIONS.md.
3. Distinguish build success, GitHub Release publication, APK repository publication, real-device testing, and desktop integration.
4. Keep application source/release responsibility separate from central APK packaging responsibility.

No repository license has been selected yet.

## Project responsibilities

See [PROJECT-RESPONSIBILITIES.md](PROJECT-RESPONSIBILITIES.md) for this repository's ownership, work boundaries, release requirements, and hand-off rules within the Raspi + Alpine + Rust App ecosystem.
