# TODO

Cross-repository tasks belong here. Application-specific coding tasks remain in their own repositories and should be linked when they affect desktop integration.

## rdesk status synchronized 2026-12-27
- [x] Record owner confirmation: all releases before the latest release were tried on the physical Raspberry Pi 1 and worked well (latest previously released version: v0.11.0).
- [x] Record current source release and ARMv6 CI/QEMU evidence: v0.12.0.
- [ ] Test rdesk v0.12.0 on the physical Raspberry Pi 1; specifically verify the new **Run as root** flow, menu and Run-dialog options, and normal application launch.
- [ ] After the v0.12.0 device test, record date, exact device/OS environment, outcomes, and any regressions in docs/rdesk.md and TESTING.md.
- [ ] Check whether apkrepo has packaged rdesk v0.12.0; the inventory's published APK version remains rdesk-0.6.0-r0 based on the 2026-12-25 index check.

## Audit completed 2026-12-21
- [x] Discover actual OldRaspi application repositories.
- [x] Inspect README/Cargo metadata and visible release assets for seven applications.
- [x] Inspect recent GitHub Actions run status where available.
- [x] Correct repository and executable names in APPLICATIONS.md.
- [ ] Verify Browser Mini's non-main default branch is intentional.
- [ ] Verify File Manager's release tag/commit relationship to the default branch.
- [x] Recheck Marberry workflow: the latest two observed runs completed with failure.
- [x] Inspect apkrepo README: it declares rfm, rpad, rsol, and rmberry packages; public APKINDEX/package availability remains unverified.

## Physical Raspberry Pi 1 validation — highest priority
- [ ] Capture exact Pi model/RAM, Alpine release, kernel, X11 version, resolution/depth, and window manager.
- [ ] Test RFM v0.1.0-preview.80 on the actual device.
- [ ] Test RPad v0.3.0 on the actual device.
- [ ] Test Calculator v0.2.0-rc.1 and explicitly verify whether the previous dynamic-loading issue is resolved.
- [ ] Test Picture Viewer v0.1.0-beta.1 on the actual device.
- [ ] Test Browser Mini nightly on the actual device, including direct-mode limitations.
- [ ] Test Solitaire nightly on the actual device.
- [ ] Investigate the failing Marberry Build and Release workflow and correct the stale beta.22 example tag in its README.
- [ ] Test Marberry v0.1.0-beta.9 on the actual device.
- [ ] Record startup, functional, stability, and memory observations in TESTING.md or a linked report.
- [ ] Do not mark an app Device tested until evidence is recorded.

## Desktop integration
- [ ] Inspect desktop entry contents for all candidate applications.
- [ ] Confirm executable names and install paths; preserve `rmberry` for Marberry.
- [ ] Verify the live signed APKINDEX and package files at the public v3.25/armhf repository before claiming APK availability.
- [ ] Confirm which applications are installed through APK packages versus manual release assets.
- [ ] Define application discovery and launch behavior from desktop entry metadata.
- [ ] Prototype the launcher only after foundational applications have device-test results.

## Shell and window manager
- [x] Implement rdesk taskbar, Start menu, Run dialog, task list/window controls, clock, and session actions.
- [x] Implement the optional integrated window-manager mode (`rdesk --wm`) with IceWM fallback.
- [ ] Verify installed window manager and current X11 session startup on the current image.
- [ ] Continue physical-device regression testing against the latest rdesk release.
- [ ] Record window discovery, focus, resize, minimize/maximize, and recovery results for the tested release.

## Release and documentation
- [x] Document installation and rollback for rdesk.
- [x] Publish ARMv6 GitHub Releases with SHA256 assets (latest observed: v0.12.0).
- [ ] Keep README, APPLICATIONS.md, TODO.md, and docs/rdesk.md synchronized with each release and device-test result.
