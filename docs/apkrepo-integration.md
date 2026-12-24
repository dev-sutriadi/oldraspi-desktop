# Central APK repository integration

This document is the cross-project contract for all OldRaspi application chats. The authoritative packaging implementation is https://github.com/dev-sutriadi/apkrepo. Re-check its current README and repo branch before making packaging changes.

## Ownership boundary

### Application repository owns
- Application source code and application-specific tests.
- ARMv6 build and test workflows.
- Git tag creation/push through GitHub Actions.
- A public GitHub Release for every testable build, including nightly and prerelease channels.
- ARMv6 binary assets, SHA-256 checksum, changelog, and test/use instructions.
- Technical metadata for the package maintainer.

### Central apkrepo repository owns
- Every APKBUILD under main/<package>/APKBUILD.
- Package name/version/release metadata and build/runtime dependency declarations.
- Alpine package build and validation.
- Signing key management, signed APKINDEX.tar.gz, and GitHub Pages publication.
- Public index/package verification and repository package inventory.

Application chats must not create or maintain APKBUILD files unless the user explicitly requests an exception.

## Target and repository endpoint

Current documented target:
- Alpine Linux 3.25.
- armhf package architecture.
- ARMv6 / Raspberry Pi 1 and Pi Zero.
- Public repository: https://apkrepo.sutriadi.com/v3.25/main.
- Published package path: v3.25/main/armhf/.

The repository's public README on branch main describes adding the public key, adding the repository URL, running apk update, and installing packages. The key is published as sutriadi-apkrepo.rsa.pub. The private signing key is stored only as the GitHub Actions secret APK_PRIVKEY; it must never be committed or copied into application repositories.

## Required application release workflow

1. Make and test the application change.
2. Build the ARMv6 artifact and inspect its ELF architecture, ABI, interpreter, and dynamic dependencies.
3. Have the application's GitHub Actions workflow create and push the version tag. Do not create/push release tags manually from a local Git checkout.
4. Publish a GitHub Release for every build that users should test. A workflow run or Actions artifact alone is not a release.
5. Attach the ARMv6 binary, SHA-256 checksum, changelog, and copy-paste usage/testing instructions.
6. State clearly whether validation is CI-only, QEMU/emulator, or physical Raspberry Pi 1.
7. Provide the central package maintainer with the immutable source commit/tag and package metadata.
8. The central maintainer updates the APKBUILD and publishes the package through apkrepo.
9. Verify that the exact package/version is in the public signed APKINDEX before saying users can install or upgrade it with apk.

Nightly, preview, alpha, beta, release-candidate, and stable releases are all valid testing channels. Package versions must increase monotonically so upgrades work. For a new upstream application build, the central recipe pins the new source commit and advances pkgver; for a recipe-only change, it advances pkgrel.

## Metadata application chats must provide

Provide a concise handoff containing:
- Source repository URL.
- Immutable source commit SHA and corresponding GitHub tag/release URL.
- Exact package name requested (if already agreed).
- Exact installed executable name.
- Build command and Cargo features/default-feature settings.
- Cargo.lock status and whether cargo fetch --locked is possible.
- Desktop entry filename and install destination.
- Icon paths/assets, if any.
- Runtime shared-library dependencies and required Alpine packages.
- Build dependencies.
- Any external utilities, fonts, data files, or environment variables required at runtime.
- Known ARMv6 limitations and test evidence.
- Binary asset name and SHA-256 value from the GitHub Release.

Do not guess dependency names or claim a package has no runtime dependencies without inspecting the binary and testing it.

## How apkrepo currently builds packages

The inspected repo branch contains:
- main/<package>/APKBUILD.
- scripts/build-in-alpine.sh.
- scripts/make-site.sh.
- .github/workflows/repo.yml.
- Public signing key under keys/.

The workflow triggers on pushes to branch repo or manual dispatch. It uses QEMU to run Alpine 3.25 on linux/arm/v6, builds recipes with abuild, checks executable ELF CPU attributes for ARMv6, creates and signs the package index, and deploys the static repository to GitHub Pages. The Pages deployment artifact is removed after publication. The build cache is not a user-facing package release.

The README documents source pinning by immutable Git commit. When source changes, update _commit and pkgver; when only the recipe changes, increase pkgrel. Source checksums must be generated/updated according to the current recipe and repository script.

## Snapshot findings on 2026-12-21

Historical snapshot. Since 2026-12-24 `rtetris` is replaced by `rblocks`; the current inventory is in [APPLICATIONS.md](../APPLICATIONS.md).

The inspected apkrepo repo branch contains APKBUILD recipes for:

| Package | Source repository | Recipe version observed | Notes |
|---|---|---|---|
| rfm | oldraspi-fileman | 0.1.0_git20261221-r0 | Desktop entry installed |
| rpad | oldraspi-text-editor | 0.3.0_git20261221-r0 | Desktop entry installed |
| rsol | oldraspi-solitaire | 0.1.0_git20261221-r0 | Desktop entry installed |
| rmberry | oldraspi-marberry | 0.1.0_beta17-r0 | Executable is rmberry |
| rpv | oldraspi-picviewer | 0.1.0_beta1-r0 | Recipe exists; main README package table omits it |
| rtetris | oldraspi-tetris | 0.1.0_alpha1-r0 | Naming conflict: recipe installs rtetris, but project command requirement is rtris |

The public README on apkrepo branch main lists only rfm, rpad, rsol, and rmberry. Thus the package documentation and recipe inventory are currently inconsistent for rpv and Tetris. The Tetris executable/package naming conflict must be resolved by the central packaging owner; application command naming must not drift.

The source-control recipes do not prove that these exact package versions are currently published in the live public APKINDEX. A live index/package verification is still required before marking them as publicly installable.

## Verification before declaring APK publication

The central maintainer should verify:
- The apkrepo Actions workflow completed successfully.
- The GitHub Pages deployment completed.
- The exact APKINDEX.tar.gz is publicly retrievable.
- The index signature validates against the published public key.
- The exact package name/version appears in the index.
- The package asset can be fetched from the published armhf path.
- Installation/upgrade on Alpine 3.25 armhf succeeds.

Only after these checks should the application inventory mark APK distribution as published. Physical-device runtime validation remains a separate status.

## Installation reference for the Raspberry Pi

Once the public index and package are verified, the normal user path is:

~~~sh
sudo wget -O /etc/apk/keys/sutriadi-apkrepo.rsa.pub https://apkrepo.sutriadi.com/sutriadi-apkrepo.rsa.pub
echo https://apkrepo.sutriadi.com/v3.25/main | sudo tee -a /etc/apk/repositories
sudo apk update
sudo apk add <package-name>
~~~

For updates, publish a higher package version and use sudo apk update && sudo apk upgrade. Do not put this installation instruction in an app release as a confirmed path until that package is actually present in the signed public index.


## Workflow state observed during this audit

At the time of this review, the latest apkrepo branch head was b63fd8ff1c743c63b706888012c7462e6b5db053, which pins rmberry to beta17. Its Actions run 50757621873 was still in progress at the package-build step; deployment had not yet completed. The preceding completed run 50757213775 (commit 52b6c8b, beta16) succeeded through ARMv6 verification and GitHub Pages deployment. An earlier run for beta15 (50756987199) failed during the Alpine package-build step.

Therefore, the latest recipe commit and the latest successfully deployed repository state were not the same at the time of inspection. Do not infer beta17 is publicly installable until its workflow completes successfully and the public package/index are checked.
