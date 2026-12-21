# Build and release policy

This policy applies to every OldRaspi application and desktop component that is distributed to the Raspberry Pi target.

## Compatibility target
The initial target is Raspberry Pi 1 / ARMv6 on Alpine Linux 3.25, package architecture armhf, using the Alpine/musl userspace. A generic ARM hard-float binary is not automatically ARMv6-compatible.

Every release must document the Rust target/toolchain, CPU baseline, floating-point ABI, libc/runtime assumptions, dynamic dependencies, linking mode, and minimum runtime requirements. Verify the target triple against the actual device; do not copy it blindly from another repository.

## Application repository responsibilities
Each application repository owns:
- Source code and application-specific tests.
- CI for formatting, tests, linting, ARMv6-compatible build, and artifact inspection.
- GitHub Actions workflow that creates and pushes version tags.
- A public GitHub Release for every testable build, including prereleases.
- ARMv6 binary assets, SHA-256 checksum, changelog, and installation/usage/testing instructions.
- Metadata for central packaging: repository URL, immutable source commit/tag, executable name, build command and Cargo features, desktop entry/icon paths, build dependencies, runtime dependencies, and known limitations.

Do not create or maintain APKBUILD in an application repository unless explicitly requested.

## Tag and GitHub Release policy
- Use increasing version identifiers. Stable semantic versions and prerelease channels such as nightly, preview, alpha, beta, and release-candidate are allowed.
- Every build intended for testing must have a public GitHub Release page; Actions artifacts alone are insufficient.
- Tag creation and push must happen through the application's GitHub Actions workflow, not a local Git command.
- Release assets must include the ARMv6 build, SHA-256 checksum, changelog, and copy-paste usage/test commands.
- State whether the artifact was only built in CI, inspected/emulated, or executed on physical Raspberry Pi 1 hardware.

## Central APK packaging responsibility
The central repository is [dev-sutriadi/apkrepo](https://github.com/dev-sutriadi/apkrepo). Its repo branch owns:
- Every APKBUILD under main/<package>/APKBUILD.
- Package name/version/release metadata and build/runtime dependency declarations.
- Alpine package build and validation.
- Signing key management, signed APKINDEX.tar.gz, and GitHub Pages publication.
- Public index/package verification and repository package inventory.

The target repository currently documents Alpine 3.25 armhf at:
https://apkrepo.sutriadi.com/v3.25/main

Application chats provide metadata and release source references; they do not independently build or publish APK packages. The central maintainer changes the source commit and package version for a new application release. A recipe-only change increments pkgrel; a new upstream application build updates the pinned source commit and pkgver. Package versions must move forward monotonically.

The apkrepo workflow runs on pushes to its repo branch (or manual dispatch), builds under Alpine armhf via QEMU, checks ARMv6 ELF attributes, signs APKINDEX.tar.gz, and deploys the static repository to GitHub Pages. Its cache is not a user-facing package release. See docs/apkrepo-integration.md.

## CI checks
As appropriate:
1. Formatting, unit tests, and lints.
2. Build intended ARMv6 artifact.
3. Inspect ELF architecture, interpreter, and dynamic dependencies.
4. Generate SHA-256 checksums.
5. Publish assets to GitHub Releases from the tag workflow.

Cross-compilation, QEMU execution, and ELF inspection do not prove full runtime compatibility on physical hardware.

## Device-side release checks
~~~sh
wget -O application https://github.com/OWNER/REPO/releases/download/TAG/ASSET
sha256sum application
file application
readelf -h application
readelf -l application
DISPLAY=:0 ./application
~~~
Compare the calculated digest with the published expected value; calculating a checksum alone is not verification.

## Distribution and installation
The normal user-facing installation path is the public APK repository, once the central maintainer has published and verified the package/index. Users should then install or upgrade through apk, not manually download a GitHub binary as the normal distribution method.

Do not state that an application is available via apk add until the exact package appears in the public signed index and has been verified.

## Hardware validation
Build success is not hardware validation. Record actual Raspberry Pi model, Alpine release, kernel, display mode, runtime behavior, and known limitations in TESTING.md or the application's own test record.