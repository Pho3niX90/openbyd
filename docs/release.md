# Releasing

A release is a `v*` tag. Pushing one publishes five things: the Python wheels to PyPI, the npm packages (`openbyd` and one `@openbyd/<platform>` per add-on), the Maven package and the NuGet package. A published version can never be replaced or reused, so a bad release is fixed by a new version, not by a second upload. Only tag when the maintainer asks.

## Steps

1. Set the version in the root `Cargo.toml`: `[workspace.package] version`, and the `version` of each `openbyd-*` entry under `[workspace.dependencies]`. The Python package takes its version from there.
2. Set the same version in the other packages: `bindings/node/package.json`, `bindings/jvm/pom.xml` and `bindings/dotnet/OpenByd/OpenByd.csproj`. Then in what tells people to install them: `bindings/jvm/README.md`, `examples/jvm/pom.xml` and `examples/dotnet/Quickstart.csproj`.
3. Run `cargo update --workspace` so `Cargo.lock` follows, and `python bindings/generate.py`, which writes the version into `bindings/surface.json` and fails when a package names another one. Commit it all.
4. Wait for CI to pass on `main`.
5. Tag that commit `v<version>` and push the tag.

Two workflows run for the tag, and both refuse one that does not match the version in `Cargo.toml`:

- `.github/workflows/release.yml` builds wheels for Linux (glibc and musl, x86-64 and ARM), Windows x64 and macOS (Intel and ARM), plus the source package, and publishes them to PyPI.
- `.github/workflows/release-bindings.yml` builds the native libraries, packs the npm, Maven and NuGet packages, installs each one on every platform, and only then publishes. [`bindings/README.md`](../bindings/README.md#releasing) describes it.

## A dry run

Start either workflow by hand (`workflow_dispatch`). Release builds every wheel without publishing. Release bindings publishes only to the registries ticked, so with none ticked it is a rehearsal too.

## What publishing depends on

- **PyPI** uses trusted publishing, so no token is stored. The `openbyd` project on pypi.org names this repository, the workflow file `release.yml` and the environment `pypi` as its publisher. If any of the three is renamed, change it on PyPI first.
- **NuGet** uses trusted publishing as well. Its policy names this repository and the workflow file `release-bindings.yml`.
- **npm and Maven Central** need the repository secrets listed at the top of `release-bindings.yml`.

## Before a release that changes commands

Anything that changes how a command is sent to a car gets a human review before the tag. See [AGENTS.md](../AGENTS.md#following-upstream).
