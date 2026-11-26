# 0048 Docker build caches

**Status** Implemented

**Legacy record** 0048. Original status `Completed`.

Reuse downloaded packages and compiled Rust dependencies on the Docker builder used for NAS preview builds. Use BuildKit cache mounts for npm, Cargo registries and Git dependencies, and the architecture-specific Cargo target directory. Export the final binary from the cache into the build stage before copying it into the runtime image.

Changing the preview version or application source rebuilds HomeFerry. Clean only the HomeFerry package from the target cache on a build-layer miss so Cargo rebuilds the binary and embeds the current dashboard even when the source context has older timestamps.

## Acceptance

- Build a cold preview on `fnos`, then change the display version and verify that a warm build reuses dependency artifacts and avoids crate downloads.
- Verify that the preview image has the expected label and displays its version from an isolated container. Keep the deployed container under operator control.

## Verification

The initial NAS preview spent about 93 seconds downloading crates and running the Cargo release build. The builder cache was seeded from that successful build. A second build with a different display version reused the downloaded crates and compiled dependencies. Its Rust build step completed in 18.5 seconds and compiled only HomeFerry. An isolated container reported the new display version.
