# Build and release policy

## Compatibility
The initial target is Raspberry Pi 1 / ARMv6 on Alpine Linux. A generic ARM hard-float binary is not automatically ARMv6-compatible.

Every release must document the Rust target/toolchain, CPU baseline, floating-point ABI, libc/runtime assumptions (including musl where applicable), dynamic dependencies, linking mode, and minimum runtime requirements. Verify the target triple against the actual device; do not copy it blindly from another repository.

## CI checks
As appropriate:
1. Formatting, unit tests, and lints.
2. Build intended ARMv6 artifact.
3. Inspect ELF architecture, interpreter, and dynamic dependencies.
4. Package executable and metadata.
5. Generate SHA-256 checksums.
6. Publish assets to GitHub Releases on a version tag.

Cross-compilation does not prove the binary runs on hardware.

## Release policy
- Use semantic version tags such as v0.1.0.
- Release from a reviewed commit.
- Attach binaries directly to GitHub Releases, not only temporary Actions artifacts.
- Include SHA-256 checksums and direct asset URLs.
- Include copy-paste install and test commands.
- State tested hardware, OS, and known limitations.
- Never claim hardware validation without an actual device test.

## Device-side checks
~~~sh
wget -O application https://github.com/OWNER/REPO/releases/download/TAG/ASSET
sha256sum application
file application
readelf -h application
readelf -l application
DISPLAY=:0 ./application
~~~
Compare the calculated digest with the published expected value; calculating a checksum alone is not verification.

Start with simple, reversible release archives/binaries. Consider Alpine APK packaging when dependencies and install/upgrade/uninstall behavior can be maintained reliably.