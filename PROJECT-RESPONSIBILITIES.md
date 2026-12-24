# Raspi + Alpine + Rust App

# Project Responsibilities and Integration Contract

This document defines the work boundary for this repository in the Raspi + Alpine + Rust App ecosystem. It is binding guidance for contributors and automation.

## Ecosystem-wide target and principles

- Primary target: Raspberry Pi 1, ARMv6 (armhf), Alpine Linux 3.25, X11, and IceWM.
- Prioritize small binaries, low RAM/CPU use, fast startup, minimal dependencies, and compatibility with original Pi hardware.
- Keep X11 and IceWM as the initial desktop foundation. Do not introduce a large desktop shell, replace the window manager, or add applications to the OS image without an explicit requirement.
- Port suitable existing software before creating a new application.
- Keep executable names consistent across source, release assets, APK contents, desktop entries, workflows, and documentation. Exceptions: Marberry uses rmberry; Ruztpi Blocks uses rblocks; Calculator uses rcalc.
- Every testable application version (preview, beta, nightly, RC, or stable) must have a GitHub Release with target binary, SHA256 checksum, installation/use/test instructions, and relevant integration metadata.
- Git tags must be created and pushed by GitHub Actions, not manually from a developer's local Git repository.
- Never equate successful compilation with QEMU testing, physical-device testing, publication, or desktop integration.

## Repository ownership map

| Repository | Owns | Does not own |
|---|---|---|
| oldraspi-desktop | Ecosystem architecture, roadmap, shared standards, integration contracts, decisions, and APPLICATIONS.md inventory | Application source, OS image build, APKBUILD/signing/publication |
| raspi-lite | Alpine image, boot/kernel/firmware, base system, X11, IceWM, system configuration, image CI and image releases | Application source/release lifecycle, APKBUILD or APK repository publication |
| apkrepo | APKBUILD, package dependencies/layout, APK build, signing, APKINDEX, and public APK repository | Application source code or OS image creation |
| Application repositories | Application source, app-specific tests, ARMv6 build, app CI, tags/releases, binaries/checksums/docs, packaging metadata | APKBUILD, signing, APKINDEX, public APK publication, OS image integration |

## Required validation vocabulary

Report these as separate facts; never collapse them into a single working status:

1. Source/unit tests passed.
2. CI build succeeded for the intended target.
3. ARMv6 ELF/ABI verification succeeded.
4. QEMU execution test succeeded (state exact CPU/model and scope).
5. Physical Raspberry Pi 1 test succeeded (state OS, hardware, and behavior tested).
6. GitHub Release and assets are available.
7. APK was built and signed.
8. Public APKINDEX and package URL were verified after deployment.
9. Desktop integration was tested (discovery, launch, arguments/file associations, window behavior, and exit).

A build or QEMU success is not proof of physical Pi compatibility. A successful Pages deployment is not proof that the public APKINDEX contains the expected package.

## Cross-repository change procedure

- Application source, binary, app tests, release workflows, and GitHub Releases belong in the application repository.
- APKBUILD, APK package dependencies/layout, signing, APKINDEX, and publication belong only in apkrepo.
- Kernel, firmware, root filesystem, X11/IceWM, image configuration, image tests, and image releases belong only in raspi-lite.
- Architecture, shared interface/desktop standards, roadmap, integration decisions, and inventory updates belong in oldraspi-desktop.
- When a change crosses boundaries, update each affected repository in its own scope. Do not copy ownership into another repository.
- Update oldraspi-desktop/APPLICATIONS.md whenever application version, executable, release, package/distribution, test evidence, or integration status changes.
- Do not claim an APK is available until package artifact, signature/index, deployment, and public repository contents have been verified.

## Release and hand-off checklist

- [ ] Correct executable name and target architecture (armv6/armhf) recorded.
- [ ] CI/build and ARMv6 verification evidence linked.
- [ ] QEMU and physical-device results reported separately.
- [ ] GitHub Release exists with binary, SHA256 checksum, and usable instructions.
- [ ] App repository provides packaging metadata; APKBUILD remains in apkrepo.
- [ ] APK and signed APKINDEX are published and public URLs verified before announcing availability.
- [ ] oldraspi-desktop/APPLICATIONS.md is updated with evidence-based status.
- [ ] Desktop entry, launch command, dependencies, and integration behavior are checked where applicable.

## This repository's role: ecosystem coordinator

This repository is the authoritative home for ecosystem architecture, roadmap, shared standards, integration contracts, design decisions, and the application inventory.

### Must do here
- Maintain architecture and roadmap for Raspberry Pi 1 / Alpine / ARMv6 / X11 / IceWM.
- Define shared application contracts: executable naming, desktop-entry conventions, file associations, configuration/data paths, dependency policy, UI behavior, and release metadata.
- Maintain APPLICATIONS.md as the cross-repository status ledger. Record source release, build evidence, APK publication evidence, physical Pi test evidence, and integration evidence separately.
- Review proposed applications and prefer ports of existing lightweight software.
- Coordinate changes across app repositories, raspi-lite, and apkrepo; do not take over their implementation work.

### Must not do here
- Do not place application source code here. The desktop shell `rdesk` is the one exception (D-011).
- Do not build or release the OS image here.
- Do not create APKBUILDs, sign APKs, or publish APKINDEX here.
- Do not mark an app device-tested or published without evidence.

### Handoffs
- App bug/feature/source/release -> relevant application repository.
- Image, kernel, firmware, X11, IceWM, base OS -> raspi-lite.
- APKBUILD, package build/signing/index/publication -> apkrepo.
- Shared contract, roadmap, inventory, and integration decision -> this repository.

## Related repositories

- [oldraspi-desktop](https://github.com/dev-sutriadi/oldraspi-desktop)
- [raspi-lite](https://github.com/sutriadi/raspi-lite)
- [apkrepo](https://github.com/dev-sutriadi/apkrepo)

For ecosystem inventory and shared desktop contracts, consult oldraspi-desktop, especially APPLICATIONS.md.
