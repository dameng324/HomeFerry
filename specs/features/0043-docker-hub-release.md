# 0043 Docker Hub release workflow

**Status** In Progress

Polish the README and publish the Linux container from GitHub version tags. The first release tag is `v0.1.0`, matching the package version. Publish `linux/amd64` with the versioned tag and `latest`. The tag workflow builds and smoke-tests the image before authenticating with Docker Hub using short-lived GitHub OIDC credentials. The destination is an eligible Docker Hub organization configured through repository variables.

## Acceptance

Validate the workflow and the Linux image, including its embedded dashboard and loopback health endpoint. Push the commit and first release tag to GitHub. Verify the tag workflow and confirm the version and `latest` tags on Docker Hub when the organization connection is available.

## Verification and publishing dependency

The workflow passed actionlint. The Linux AMD64 image built locally and served `/healthz`, the dashboard, JavaScript and CSS from a read-only container. Compose resolved both the local build tag and a configured Docker Hub image reference. Windows formatting, strict Clippy, 50 Rust tests and nine web tests passed.

The [`v0.1.0` tag run](https://github.com/dameng324/HomeFerry/actions/runs/45792883612) also built the image and passed the smoke test on GitHub. Publishing stopped at the OIDC configuration check. The separate Linux Rust run found a fixture using the existing temporary directory rather than a private child directory. The fixture now creates its state in a private child directory.

The `dameng324` Docker Hub namespace is a personal account. Docker Hub image push through OIDC requires an eligible organization, a repository-scoped connection and the corresponding GitHub Actions variables.
