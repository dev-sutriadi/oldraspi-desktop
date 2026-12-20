# Applications

Keep this inventory evidence-based. Update it after repository audit and device tests.

| Application | Repository | Role | Current status |
|---|---|---|---|
| File Manager | https://github.com/dev-sutriadi/oldraspi-file-manager | File browsing | Existing project; audit and device validation required |
| Text Editor | https://github.com/dev-sutriadi/oldraspi-text-editor | Text/source editing | Existing project; audit and device validation required |
| Calculator | https://github.com/dev-sutriadi/oldraspi-calculator | Calculator | Existing project; previously reported dynamic-loading issue; verify current fix |
| Picture Viewer | Repository URL to verify | Image viewing | Candidate; implementation status to verify |
| Terminal | Not selected | Shell access in a GUI window | Evaluate existing lightweight options first |
| Settings | Not created | Desktop/session configuration | Later phase |

## Status vocabulary
- Planned: no implementation.
- In development: implementation is changing.
- Build verified: intended target build succeeds.
- Device tested: stated release executed on actual Raspberry Pi hardware.
- Integrated: launcher discovery, launch, window behavior, and exit tested.
- Blocked: specific reproducible issue prevents progress.

Build-verified does not mean device-tested or integrated.

## Audit fields
For each repository record default branch, latest commit/tag, workflow, target triple, ABI/libc assumptions, dynamic dependencies, install paths, desktop entry, CLI arguments, device test date/environment, startup time, RSS observations, and known issues.

## Integration expectations
Graphical applications should install a desktop entry with accurate Name, Exec, Type, and optional Icon/Categories fields; use stable executable names; provide useful errors; avoid root for normal use; and document runtime dependencies. See docs/application-integration.md.