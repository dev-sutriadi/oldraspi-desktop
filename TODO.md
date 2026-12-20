# TODO

Cross-repository tasks belong here. Application-specific coding tasks remain in their own repositories and should be linked when they affect desktop integration.

## Immediate
- [ ] Audit all existing application repositories, branches, tags, workflows, dependencies, and release assets.
- [ ] Verify exact Raspberry Pi model/RAM and Alpine/X11 environment.
- [ ] Confirm installed window manager and session startup method.
- [ ] Verify current Alpine release, kernel, display depth, and memory from device output.
- [ ] Recheck calculator dynamic-loading issue and current fix.
- [ ] Complete file manager refactor and device test.
- [ ] Inspect latest text editor progress and release.
- [ ] Identify picture viewer repository and implementation status.
- [ ] Maintain one application test matrix.

## Desktop shell
- [ ] Select smallest useful prototype scope.
- [ ] Define desktop-entry discovery and launch behavior.
- [ ] Prototype launcher without a heavyweight GUI toolkit.
- [ ] Test X11 window/task discovery with the verified window manager.
- [ ] Add a minimal panel after launcher behavior is stable.

## Release
- [ ] Document installation and rollback for desktop preview.
- [ ] Add tag-triggered release workflow when shell implementation is ready.
- [ ] Publish checksums and direct asset links.