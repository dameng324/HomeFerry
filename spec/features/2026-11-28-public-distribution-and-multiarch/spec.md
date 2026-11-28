# Public container, multi-architecture and binary releases

**Status** Draft

**Drafted** 2026-11-28

**Approval** Pending review.

## Problem and scope

First-time users currently face high installation friction:
1. The quick start asks Linux and NAS users to log in to GHCR with a GitHub personal access token (`read:packages`) before pulling the image.
2. The container release workflow builds only `linux/amd64`, excluding ARM64 hosts such as Raspberry Pi, ARM NAS hardware, and Apple Silicon Docker environments.
3. Non-Docker users on Windows and Linux must install the Rust toolchain, MSVC Build Tools, and Node.js 22 to build from source because no prebuilt executables are published on GitHub Releases.
4. Compose setup requires manually discovering and duplicating the host IPv4 address across `HOMEFERRY_HAP_ADDRESS` and `HOMEFERRY_BIND_IP`.

This feature covers public image access, multi-architecture container publishing, prebuilt release binaries, and streamlined host deployment setup. Package-manager feeds (Homebrew, Winget, APT) and Docker Desktop bridged-network mDNS relays are outside this scope. [Container deployment](../../current/deployment.md) · [Container releases](../2026-11-26-container-releases/spec.md)

## Requirements

1. **Public GHCR package**: Publish `ghcr.io/<owner>/homeferry` with anonymous pull access and remove the `docker login ghcr.io` and token prerequisites from [the quick start](../../../README.md#headless-nas-such-as-flynas) and [deployment docs](../../current/deployment.md#linux-docker-compose).
2. **Multi-architecture container images**: Extend the tag release workflow to build and publish a multi-arch OCI manifest covering both `linux/amd64` and `linux/arm64`, preserving the existing rootless user (`10001:10001`), `/state` permissions, health check, and Compose smoke verification on `linux/amd64` (plus `linux/arm64` smoke checks when runner support or QEMU verification is available).
3. **Prebuilt GitHub Release binaries**: On stable `vX.Y.Z` tags, attach reproducible release archives (with embedded `web/dist` assets and SHA-256 checksums) for Windows x64 (`homeferry-windows-x86_64.zip`) and Linux (`x86_64` and `aarch64` tarballs) to the corresponding GitHub Release.
4. **Streamlined NAS and LAN setup**: Evaluate optional interface-name or private-IPv4 auto-detection (or clearer startup suggestions when `HOMEFERRY_HAP_ADDRESS` / `HOMEFERRY_BIND_IP` is unset) while preserving explicit IP overrides and the rule that non-loopback dashboard access requires administrator credentials. Add tested deployment notes for common NAS platforms (e.g., fnOS/flyNAS, Synology, Unraid).

## Open decisions

- Decide whether `linux/arm64` builds use native ARM64 GitHub-hosted runners (`ubuntu-24.04-arm`) or cross-compilation/QEMU, balancing CI build duration and caching.
- Decide whether Linux release binaries use `gnu` or `musl` targets for maximum portability across host distributions.
- Decide the exact semantics for optional LAN IP auto-detection so multi-homed hosts or VPN interfaces cannot silently advertise an unintended address over mDNS.

## Acceptance criteria

- An unauthenticated `docker compose pull` succeeds for `ghcr.io/dameng324/homeferry:latest` and versioned tags on both `linux/amd64` and `linux/arm64`.
- Tagging `vX.Y.Z` creates or updates a GitHub Release containing verified Windows x64, Linux x86_64, and Linux aarch64 archives with matching checksums and embedded dashboard assets.
- Starting the downloaded Windows or Linux binary directly launches the embedded dashboard without requiring Rust or Node.js on the target machine.
- Quick-start documentation reflects zero-login container pulls and downloadable release binaries.

## Verification

Pending review and implementation.
