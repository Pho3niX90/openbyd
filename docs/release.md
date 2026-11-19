# Releasing

A release is a `v*` tag. Pushing one builds the wheels and publishes them to PyPI. A published version can never be replaced or reused, so a bad release is fixed by a new version, not by a second upload. Only tag when the maintainer asks.

## Steps

1. Set the version in the root `Cargo.toml`: `[workspace.package] version`, and the `version` of each `openbyd-*` entry under `[workspace.dependencies]`. The Python package takes its version from there.
2. Run `cargo update --workspace` so `Cargo.lock` follows, then commit both files.
3. Wait for CI to pass on `main`.
4. Tag that commit `v<version>` and push the tag.

The Release workflow (`.github/workflows/release.yml`) builds wheels for Linux (glibc and musl, x86-64 and ARM), Windows x64 and macOS (Intel and ARM), plus the source package. Its publish job refuses a tag that does not match the version in `Cargo.toml`.

## A dry run

Start the Release workflow by hand (`workflow_dispatch`) to build every wheel without publishing. The publish job only runs for a tag.

## What publishing depends on

Publishing uses PyPI trusted publishing, so no token is stored. The `openbyd` project on pypi.org names this repository, the workflow file `release.yml` and the environment `pypi` as its publisher. If any of the three is renamed, change it on PyPI first.

## Before a release that changes commands

Anything that changes how a command is sent to a car gets a human review before the tag. See [AGENTS.md](../AGENTS.md#following-upstream).
