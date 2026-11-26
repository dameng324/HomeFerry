# 0043 Container releases

**Status** Implemented

**Legacy record** 0043. Original status `Completed`.

Polish the README and publish a Linux AMD64 container to GitHub Container Registry from stable Git version tags. Build and smoke-test the image, push versioned and `latest` tags with the workflow's short-lived GitHub token, then verify the remote image and matching digests.

## Acceptance

Validate the workflow and the Linux image, including its embedded dashboard and loopback health endpoint. Push the release commit and tag to GitHub. Verify that the workflow pulls the published image and that both remote tags resolve to the same digest.

## Release history

The initial [`v0.1.0` tag run](https://github.com/dameng324/HomeFerry/actions/runs/45792883612) built and tested the container on GitHub. Publishing to Docker Hub stopped at the organization OIDC configuration check. The maintainer chose GitHub Container Registry for the image. The first GHCR tag is `v0.1.1`, matching the package versions and including the Linux appliance fixture permission fix.

## Verification

Windows formatting, strict Clippy, 50 Rust tests, nine web tests and production builds passed. Actionlint validated the tag workflow. Compose resolved the versioned GHCR image name.

The [`v0.1.1` workflow run](https://github.com/dameng324/HomeFerry/actions/runs/45794675694) built and smoke-tested the image, pushed both tags, and pulled the published image from GHCR. The `v0.1.1` and `latest` tags resolved to `sha256:b88377a6bd1beb6b901ce1687a4ec81bbe487be60521f34a2b665f89789acfd5`. Pulls require package access.
