# TODO

Cross-repository tasks belong here. Application-specific coding tasks remain in their own repositories and should be linked when they affect desktop integration.

## Immediate
- [ ] Audit all existing application repositories, branches, tags, workflows, dependencies, and release assets.
- [ ] Verify exact Raspberry Pi 1 model/RAM and Alpine/X11 environment.
- [ ] Confirm installed window manager and session startup method.
- [ ] Verify current Alpine release, kernel, display depth, and memory from device output.
- [ ] Recheck calculator dynamic-loading issue and current fix.
- [ ] Complete file manager refactor and device test.
- [ ] Inspect latest text editor progress and release.
- [ ] Reconcile apkrepo README package list with the recipes present on branch repo.
- [ ] Resolve the Tetris executable/package naming discrepancy (rtris project command versus rtetris in current APKBUILD).
- [ ] Verify public APKINDEX and package availability before marking any application as APK-published.
- [ ] Maintain one application test matrix including GitHub Release, APK publication, device test, and desktop integration as separate fields.

## Desktop shell
- [ ] Select smallest useful prototype scope.
- [ ] Define desktop-entry discovery and launch behavior.
- [ ] Prototype launcher without a heavyweight GUI toolkit.
- [ ] Test X11 window/task discovery with the verified window manager.
- [ ] Add a minimal panel after launcher behavior is stable.

## Release and distribution
- [ ] Ensure every testable application build has a GitHub Release with ARMv6 asset, SHA-256, changelog, and test instructions.
- [ ] Ensure application tag workflows create and push tags; do not use local Git tag/push for release automation.
- [ ] Provide central apkrepo maintainer with immutable source commit and complete packaging metadata.
- [ ] Confirm monotonically increasing APK package versions for updates.
- [ ] Verify signed public APKINDEX and package before documenting apk add availability.
- [ ] Document installation and rollback for desktop preview.