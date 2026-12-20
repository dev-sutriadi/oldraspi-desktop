# OldRaspi Desktop

A lightweight desktop environment and native application ecosystem for the original Raspberry Pi generation, especially Raspberry Pi 1 (ARMv6) running Alpine Linux.

## Goals
- Make Raspberry Pi 1 useful as a small Linux desktop without a heavyweight desktop environment.
- Integrate existing OldRaspi applications while keeping their repositories and release cycles independent.
- Prefer Rust for new native components and suitable ports.
- Minimize memory use, CPU load, startup time, background services, and dependencies.
- Treat real-device testing as the authority for compatibility.
- Publish testable binaries through Git tags and GitHub Releases, with checksums and direct usage instructions.

## Initial target
The reported target is Raspberry Pi 1 / ARMv6, Alpine Linux, kernel 6.18.68-0-rpi, and X11. This is a working profile, not proof that every component has been tested on that exact setup. See TESTING.md.

## Repository responsibilities
This is the umbrella repository for architecture, roadmap, integration contracts, design rules, testing procedures, decisions, and desktop-shell development. Individual applications retain their own source repositories, CI, tags, and releases.

## Documentation
- ROADMAP.md — phased plan and exit criteria
- ARCHITECTURE.md — system layers and technology direction
- APPLICATIONS.md — application inventory and validation state
- DESIGN.md — UI/UX principles
- BUILD.md — ARMv6 build and release policy
- TESTING.md — hardware test procedure
- DECISIONS.md — architecture decision log
- TODO.md — cross-project task list
- docs/desktop-shell.md — shell scope
- docs/window-management.md — window manager strategy
- docs/application-integration.md — integration contract
- docs/performance.md — measurement policy

## Current status
Foundation and integration planning. Existing applications have different implementation and validation states. The desktop shell described here is a target, not a completed product.

## Working rules
1. Inspect related project work before creating a new component.
2. Record significant architecture changes in DECISIONS.md.
3. Distinguish build success from actual Raspberry Pi testing.
4. Every testable release should have a tag, direct release assets, SHA-256 checksum, and copy-paste device instructions.

No repository license has been selected yet.