# Contributing to OldRaspi Desktop

This repository coordinates the architecture and integration of the lightweight Raspberry Pi desktop ecosystem. Read this document before starting work in any related repository.

## Target and priorities

- Primary target: Raspberry Pi 1 / ARMv6 / Alpine Linux 3.25 / armhf / X11.
- Prefer porting suitable existing applications to Rust before creating replacements.
- Optimize binary size, RAM, CPU use, startup time, and dependency count.
- Treat physical Raspberry Pi 1 testing as the final compatibility evidence. A successful build or QEMU run is not equivalent.

## Repository boundaries

| Repository | Owns |
|---|---|
| [oldraspi-desktop](https://github.com/dev-sutriadi/oldraspi-desktop) | Architecture, roadmap, design, integration contracts, desktop-shell direction, documentation, and `APPLICATIONS.md` |
| [raspi-lite](https://github.com/sutriadi/raspi-lite) | Alpine image, boot/kernel/firmware, base system, X11, IceWM, image CI, QEMU and physical-device validation, image releases |
| [apkrepo](https://github.com/dev-sutriadi/apkrepo) | All APKBUILD recipes, Alpine packaging, package signing, APKINDEX, and public APK publication |
| Application repositories | Rust source, application tests, ARMv6 CI/builds, tags/releases, binary assets, checksums, usage instructions, and packaging handoff metadata |

Do not move work across these boundaries without an explicit reason. Application repositories must not create APKBUILD files unless specifically requested. Do not add optional applications to the base OS image; distribute them as APK packages.

## Development workflow

1. Review this repository's architecture, roadmap, existing application inventory, relevant decisions, and related project conversations before creating a new component.
2. Check existing repositories and applications for reusable implementations; avoid duplicate applications and inconsistent interfaces.
3. Keep components modular and follow the current X11 + IceWM baseline. Do not introduce a heavyweight desktop shell or replace the window manager without an approved roadmap need.
4. Record significant architecture or compatibility decisions in `DECISIONS.md`.
5. Keep executable names identical across source, release assets, APK install paths, desktop entries, workflows, and documentation. Special names: Marberry uses `rmberry`; Ruztpi Blocks (formerly rtris) uses `rblocks`.
6. Update `APPLICATIONS.md` whenever application, executable, release, package, integration, or test status changes. Track the OS image as a platform component, not as an ordinary desktop application.

## Release and distribution handoff

Application repositories publish a GitHub Release for every testable build, including preview/nightly/alpha/beta/RC. The application's GitHub Actions workflow must create and push tags; do not create release tags with local Git commands. Each release should include the ARMv6 binary, SHA-256 checksum, changelog, and install/use/test instructions.

The central apkrepo maintainer owns APKBUILD and package publication. Application maintainers provide immutable source commit/tag, executable name, Cargo build command/features, desktop entry and icon paths, build/runtime dependencies, external assets, binary checksum, known limitations, and test evidence. See [BUILD.md](BUILD.md) and [docs/apkrepo-integration.md](docs/apkrepo-integration.md).

Normal application distribution is the public APK repository:
https://apkrepo.sutriadi.com/v3.25/main

Do not claim an APK is installable until the exact package/version is present in the public signed APKINDEX and the package can be retrieved. Increase package versions for every update so `apk upgrade` can deliver it.

The OS image is released only through GitHub Releases in `raspi-lite`; it is not an APK.

## Evidence and status reporting

Always report these independently where applicable:

- CI/build result.
- Artifact/ELF inspection result.
- QEMU result.
- Physical Raspberry Pi 1 result.
- GitHub Release availability.
- APK build and public APKINDEX verification.
- Desktop integration result.

Use “not tested” rather than implying success. A release or successful CI job does not prove physical-device operation.

## Required project records

Keep these documents synchronized with actual implementation:

- `APPLICATIONS.md`: application inventory and independent status fields.
- `ROADMAP.md`: planned phases and exit criteria.
- `ARCHITECTURE.md`: system layers and component boundaries.
- `BUILD.md`: application build/release policy.
- `TESTING.md`: test protocol and evidence.
- `docs/apkrepo-integration.md`: application-to-package-maintainer handoff.
- `DECISIONS.md`: significant technical decisions.

For image-specific build and release procedures, follow the raspi-lite repository's `BUILD.md`. For APK recipe and publication procedures, follow apkrepo's `CONTRIBUTING.md`.
