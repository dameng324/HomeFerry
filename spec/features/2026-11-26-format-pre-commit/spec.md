# Rust Format Pre-commit Hook

**Status** Implemented

**Legacy record** 0004. Original status `Completed`.

## Background

The service and the isolated HAP probe have separate Cargo manifests. CI checks formatting for both.

## Goals

Run the same formatting checks when a developer commits from a clone with Lefthook installed.

## Non-goals

Automatic formatting, test execution and linting are outside this hook.

## Requirements

The hook fails the commit if either Rust package fails `cargo fmt --all -- --check` for its manifest. The checks preserve the working tree and index. Onboarding documents the local setup command.

## Technical Design

Declare two pre-commit jobs in `lefthook.yml`. Use the repository root as the working directory and pass the isolated manifest explicitly for the probe. Lefthook uses the staged version of partially staged files while the checks run.

## Acceptance Criteria

- `lefthook install` sets up the local Git pre-commit hook.
- A formatted snapshot passes both jobs. A bad format in either package blocks a Git commit.
- The current specs and contributor documentation describe the installed hook and its scope.

## Test Plan

Run the hook in the development clone. Use a temporary repository to exercise real commits with independently unformatted service and probe sources and then a formatted snapshot. Verify that a formatted unstaged edit cannot mask an unformatted staged version of the same file.

## Acceptance Results

Lefthook 2.2.2 installed the local hook and both jobs passed in the development clone. Git rejected unformatted service and probe commits in a temporary repository and accepted the formatted snapshot. The partially staged test rejected the commit and preserved both file versions.

## Open Questions

None.
