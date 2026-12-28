# openbyd

openbyd is a Rust port of [pyBYD](https://github.com/jkaberg/pyBYD), an unofficial client for the BYD overseas app API, with bindings for Python, TypeScript, Java and Kotlin, and C#. pyBYD is the reference: openbyd must behave the same, and every ported piece is tested against it. The people who use it run long-lived services that poll and command real cars.

This file applies to people and to coding agents. Read it before changing anything.

## What we will not compromise on

### 1. The same answers as pyBYD

Every function ported from pyBYD is reachable by a call name and compared with pyBYD, on recorded cases and on random ones. A port without this is not done. Where pyBYD's behaviour looks like a bug, port the bug and say so in a comment: callers move between the two libraries and must see no difference.

### 2. Safe around real cars

This code unlocks doors, opens windows and starts the climate on cars people own. Tests never contact BYD. Send what pyBYD sends, retry only where pyBYD retries, and fail with the error pyBYD raises. Anything that changes how a command is sent to a car gets a human review before release.

### 3. No real data in the repository

The repository is public. Test data is synthetic: `TESTVIN0000000001`, `user@example.com`, coordinates such as `52.0, 4.0`, tokens that are strings of `X`. Never commit a real VIN, account name, token, location or plate, including inside a captured reply.

### 4. Fast, and never blocking the caller

openbyd began because pyBYD's cipher held the event loop for about 130 ms per request (a millisecond or two since pyBYD 0.0.86). `openbyd-protocol` does no I/O, and nothing in `openbyd-client` blocks the executor. The Python bindings release the GIL around work done in Rust. Measure before and after when you touch the cipher, signing or model parsing.

### 5. One contract for every binding

A model serialises to exactly what pyBYD's `model_dump(mode="json")` gives for the same input. That JSON is the compatibility contract for the Rust crates, the package of every language and the command-line tool. A binding adds no behaviour of its own.

## How we like to work

This is a port, not a redesign. Mirror pyBYD's names, files and order of operations, so a reader can hold the two code bases side by side. Do not improve on upstream here; send the improvement upstream and port it when it lands.

Keep it plain. Prefer a small helper to a macro and a plain `match` to a framework. Do not add machinery for cases pyBYD does not have.

The rest of this file is good defaults more than hard rules, except the five points above. The maintainer's instructions override anything here. If a rule fights the task in front of you, say so and get a sign-off before breaking it.

Much of the work is done by several agents at once. See [Working in parallel](#working-in-parallel).

## A small glossary

- **you** means whoever is reading this file and changing openbyd.
- **we** and **maintainers** mean the people who own this repository.
- **upstream** and **the reference** mean pyBYD at the commit in `parity/UPSTREAM_COMMIT`, fetched from the repository in `parity/UPSTREAM_REPO`. Not a newer commit and not an older one. That commit is **the pin**.
- **parity call** means a ported function reached by name, taking and returning JSON. Its **call name** follows the pyBYD file, such as `hashing.md5_hex`.
- **oracle** means the Python function that says what pyBYD answers for a call.
- **group** means one module in `parity/groups/`: the oracles for one pyBYD file and the cases to try.
- **recorded vectors** means pyBYD's answers for a group's fixed cases, written to `crates/*/tests/vectors/` and replayed by the Rust tests without Python.
- **fuzz** means random cases compared live with pyBYD by the Python tests.
- **flow** means an `async` function of pyBYD's `_api` package: it builds a request, posts it and interprets the reply.
- **trace** means what a flow did against a script: every post and sleep, the result, and the session's guest state afterwards.
- **`Env`** means everything a flow may touch outside itself: the clock, randomness, sleeping and the HTTP post.
- **surface audit** means the check that every public pyBYD symbol has a parity call (`parity/surface.py`).
- **binding** means a way to call the Rust core from another language: the Python, TypeScript, Java and Kotlin, and C# packages.

## The four ways to hurt yourself

1. **Talking to BYD.** Never log in to a BYD account or send anything to BYD's servers unless the maintainer asks for it in this conversation. In some regions a new login ends the account's other sessions, so one test login can log a running service out. A command acts on a real car.
2. **Recording from the wrong pyBYD.** `parity/generate.py` records whatever the installed pyBYD answers and stamps the file with the pinned commit without comparing the two. Before you record, `pip freeze` must show `pybyd @ git+...@<the commit in parity/UPSTREAM_COMMIT>`. Never edit a vector by hand, and never re-record a vector or loosen an oracle to make a test pass.
3. **Committing real data.** A captured reply holds a VIN, a location and tokens, and its times and odometer say when a car was driven. Scrub it before it enters the worktree, not before the commit, move the times and the odometer by a constant, and do not count on `python/tests/test_corpus.py` to catch what you missed.
4. **Pushing a `v*` tag.** It publishes to PyPI, npm, Maven Central and NuGet, and a published version can never be replaced or reused. Never tag unless the maintainer asks. See [Releasing](docs/release.md).

## Done means every layer

The most common defect in a port is a function that matches pyBYD on the inputs you tried and nowhere else, or that exists in Rust and cannot be reached from a binding. Before calling a port done, walk this list and say which entries applied:

- **The split.** The pure part is in `openbyd-protocol` and takes the time and any random value as arguments. The part that waits or posts is in `openbyd-client` and reaches the outside only through `Env`.
- **Parity call.** The function answers under its call name in its module's `parity_call`.
- **Oracle and cases.** The group has an oracle for it, a recorded source and a fuzz source.
- **Awkward inputs.** The cases reach empty values, missing keys, wrong types, sentinels (`""`, `"--"`, `-1`, `NaN`), numbers as strings, non-ASCII text and very large values. Fuzz sources generate these on purpose.
- **Errors.** Where pyBYD raises, openbyd fails with the same class name. For a flow, every code it maps and every way out of its loops has a case.
- **Vectors.** You recorded your own groups, and `python parity/generate.py --check` is clean. Without group names it checks every group, which matters after a change to `parity/corpus/`: several groups build their cases from it.
- **Surface audit.** `python parity/surface.py` no longer lists the symbol. A symbol left out on purpose is in `parity/surface_exceptions.py` with its reason.
- **Bindings.** What a caller could do with pyBYD, they can reach from `python/openbyd`, with a typed stub in `_native.pyi`, and from the other languages through `openbyd-host` and `bindings/spec.py` ([rules](#the-other-languages-bindings)). `python bindings/generate.py --check` is clean. Or you say why not.
- **Unit tests.** Anything parity cannot reach has one: error paths, argument checks, private helpers.
- **Docs.** The README's status table is still true, and no existing guidance became wrong. Apply the [documentation rules](#documentation) before adding anything.

How to port a function, a model or a flow: [port-pybyd](.agents/skills/port-pybyd/SKILL.md). When a comparison fails: [debug-parity](.agents/skills/debug-parity/SKILL.md).

## Setup

You need a Rust toolchain and Python 3.11 or newer.

```sh
python scripts/setup_worktree.py
```

It makes `.venv`, installs maturin, pytest and pyBYD at the pinned commit, and builds the extension into it. It is safe to run again, and it is what to run after `parity/UPSTREAM_COMMIT` changes. It writes a virtual environment and a release build, about half a gigabyte, into the checkout; `CARGO_TARGET_DIR` moves the build. Par3 offers it as "Setup Worktree" (`par3.json`). While `.t3/setup-running` exists it is at work: wait for it instead of installing anything yourself. It ends with `.t3/setup-done` or `.t3/setup-failed`, which holds the error.

To read pyBYD's source, check the pinned commit out next to this repository:

```sh
git clone https://github.com/jkaberg/pyBYD ../pybyd-ref
git -C ../pybyd-ref fetch "$(cat parity/UPSTREAM_REPO)" "$(cat parity/UPSTREAM_COMMIT)"
git -C ../pybyd-ref checkout "$(cat parity/UPSTREAM_COMMIT)"
```

## Verifying

Run these with `.venv` active.

```sh
cargo test --workspace --exclude openbyd-py   # Rust unit tests and recorded vectors
python parity/dev_install.py                  # rebuild the extension after a Rust change
python parity/generate.py <group>             # re-record a group's vectors from pyBYD
python parity/generate.py --check             # fail if any vector file is out of date
pytest                                        # Python tests, including random comparison with pyBYD
OPENBYD_FUZZ=5000 OPENBYD_PARITY_SEED=x pytest python/tests/test_parity.py   # a longer, different random run
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
cargo llvm-cov --workspace --exclude openbyd-py --exclude openbyd-node --summary-only   # line coverage
python bindings/generate.py                   # write the bindings' typed layers (needs the pinned pyBYD)
python bindings/generate.py --check           # fail if any generated file is out of date
```

Each binding's own build and tests are in [`bindings/README.md`](bindings/README.md).

- While you iterate, run one thing: `cargo test -p <crate> <name>` or `pytest python/tests/test_parity.py -k <group>`.
- `pytest` tests the installed extension, not your source tree. After a Rust change, run `python parity/dev_install.py` first or you are testing the old build.
- Do not use `maturin develop`. It writes the compiled module into `python/openbyd/`.
- Before you hand work over, run the Rust tests, both `generate.py --check` commands, `pytest`, clippy and the format check. CI runs the same, plus coverage, the Node, JVM and .NET packages' tests, and a random run with a fresh seed.
- A failure in a random run is real even when the default seed passes. Reproduce it with the seed CI printed.

## Tests

- Everything is covered by tests. New code needs parity cases, and unit tests for anything parity cannot reach.
- Line coverage of the Rust crates (without `openbyd-py` and `openbyd-node`) stays at or above 90%, and so does `python/openbyd`. CI enforces both. Hold each crate to it, not only the total.
- Tests never contact BYD. Flows run against the scripted environment (`openbyd_client::scripted`); anything that needs a socket uses the fake server (`openbyd_client::testing`).
- Extend before you add. When a group or a test table already covers the behaviour, add a case there.
- A flow's test does not sleep or read the wall clock. Its time comes from the script.

## Pull requests and commits

- Never open a pull request, push or tag unless the maintainer asks.
- Commit messages say what changed and why, in plain prose. No tool or AI attribution lines, in commits or pull requests.
- A pull request states the problem in a sentence or two, then the change, then how it was checked: which groups, and the seed of the random run.
- One problem per pull request. See [CONTRIBUTING.md](CONTRIBUTING.md).
- The pull request the upstream watch opens ports nothing. It moves the pin and shows what broke; do the port on that branch.

## Documentation

Most changes need no documentation change. The code, the recorded vectors and pyBYD itself already say what the behaviour is.

- `README.md` is for people who use the library: what works today, how to install it and how to call it. Update its status table when a part becomes usable.
- `docs/` holds what the source cannot show: how the parity framework is meant to be used, decisions about representation (integers are `i64`, how floats print), and procedures. Before adding a paragraph, ask what a porter would get wrong without it. If reading the code answers the question, leave it out.
- Do not list models, fields or endpoints, narrate control flow, or append a summary of your change.
- A reason that belongs to one place goes in a short comment there. A ported upstream bug always gets one.
- Each file in `openbyd-protocol/src` and `openbyd-client/src/api` names the pyBYD file it ports in its first doc line. Public items have a doc comment that says what the thing is for, not what the code does.
- When a rule or decision changes, rewrite the text. Do not append the new behaviour beside the old.

## Plans and work artifacts

- Do not commit plans, research notes, briefs, hand-over reports or scratch files. Keep them outside the worktree. `.plans/` is ignored only as a safety net.
- Do not commit build output, coverage files or virtual environments.
- Captured payloads stay out of the worktree until they are scrubbed. Scrubbed samples go in `parity/corpus/`.

## How it works

A call starts in `openbyd-client`. A flow, which is one function of pyBYD's `_api` package, asks `openbyd-protocol` to build and sign the request from the config and the session. It posts it through `Env::post_secure`, which wraps the outer payload in the envelope cipher from `openbyd-crypto` and unwraps the reply. The protocol crate then checks the reply's code, maps a failure to pyBYD's exception class and parses the data into a model. BYD also pushes events over MQTT; the client keeps that connection and decodes the messages the same way.

Everything a flow needs from outside comes through `Env`. That is why the same flow runs against BYD in production and against a script in the tests, and why its trace can be compared with pyBYD's step by step.

Beside the real entry points, every ported function answers a parity call. [Parity](docs/parity.md) explains the framework and its rules.

## Where code lives

| Path | What it is |
|---|---|
| `crates/openbyd-crypto` | The envelope cipher. No dependencies. |
| `crates/openbyd-protocol` | Signing, envelopes, models, error codes, request building. No network, no clock, no randomness. |
| `crates/openbyd-client` | The async client. `api/` ports pyBYD's `_api` flows, generic over `Env` (`env.rs`). `http/` is the real `Env`, `mqtt/` the push channel, `scripted.rs` the scripted `Env` the parity tests use, `testing.rs` a fake BYD server. |
| `crates/openbyd-cli` | The `openbyd` command-line tool. |
| `crates/openbyd-py` | Python bindings, imported as `openbyd._native`. |
| `python/openbyd` | The Python package. |
| `crates/openbyd-host` | The client by method name, with JSON in and out: the one layer the other languages' bindings share. |
| `crates/openbyd-node`, `crates/openbyd-capi` | `openbyd-host` as a Node add-on, and as a C library (`include/openbyd.h`) for the JVM and .NET. |
| `bindings/` | The TypeScript, Java and Kotlin, and C# packages (`node/`, `jvm/`, `dotnet/`), and what generates their typed layers: `spec.py`, `generate.py`, `gen/`. See [`bindings/README.md`](bindings/README.md). |
| `python/tests` | Python tests, including the live comparison with pyBYD. |
| `examples/` | A small program in each language, runnable against the fake server. The Rust one is `crates/openbyd-client/examples/quickstart.rs`. |
| `parity/` | The parity framework, the groups, the vector generator and the surface audit. `corpus/` holds scrubbed sample payloads. |
| `crates/*/tests/vectors` | Recorded pyBYD answers: `openbyd-protocol`'s for pure calls, `openbyd-client`'s for flows. |
| `bench/` | Benchmarks against pyBYD, and the replay of recorded scenarios. See [`bench/README.md`](bench/README.md). |
| `docs/` | [Index](docs/README.md). |

Where pyBYD does arithmetic on a datetime in a time zone (a daily plan's next run), openbyd uses the [`wallclock`](https://github.com/Pho3niX90/wallclock) crate, which follows Python's `datetime` and `zoneinfo` and is tested against CPython in its own repository.

## Taste

- No `unsafe`. The workspace forbids it outside the crates that cross into another language (`openbyd-py`, `openbyd-node`, `openbyd-capi`).
- Complexity belongs at the edge. The protocol crate stays pure, flows stay a straight transcription of pyBYD, and the transports carry the awkward parts.
- Mirror pyBYD's names (`get_vehicle_realtime`, `VehicleRealtimeData`, field names in snake_case).
- Read the clock and draw random values where pyBYD does, in the same order. A flow calls `env.now_ms()` wherever pyBYD calls `time.time()`.
- Field order is dump order. A struct's fields are in pyBYD's declaration order.
- Default to no comment. Write one for a constraint, an upstream quirk or an invariant the code cannot show.
- Add a dependency only when the standard library and what is already in the workspace cannot do the job, and say so in your hand-over.

## The other languages' bindings

TypeScript, Java and Kotlin, and C# share one layer, `openbyd-host`, and each has a typed layer generated from `bindings/spec.py` and from pyBYD's own models. [`bindings/README.md`](bindings/README.md) describes it. The rules:

- **Nothing language-specific goes into `openbyd-host`, and no client logic goes into a binding.** A binding loads the native library, names methods, converts JSON to its types and runs callbacks on its own threads. If two bindings need the same behaviour, it belongs in `openbyd-host`.
- **A new or changed method is three steps:** the arm in `crates/openbyd-host/src/client.rs` (and its name in `ASYNC_METHODS` or `SYNC_METHODS`), its description in `bindings/spec.py`, then `python bindings/generate.py`. `cargo test -p openbyd-host --all-features` fails when the two disagree.
- **Never edit a generated file** (`bindings/node/src/generated`, `bindings/jvm/src/generated`, `bindings/dotnet/OpenByd/Generated`). Change the spec or the emitter in `bindings/gen/` and regenerate. CI runs `generate.py --check`.
- **The shapes of pyBYD's models are never written by hand.** They are read from the pyBYD installed, so the published types move with `parity/UPSTREAM_COMMIT`.
- **Every package keeps its three kinds of test:** the client end to end against the fake server and the test broker (`openbyd_host::testing`), the recorded vectors through its native library, and every recorded pyBYD model dump read into its types.
- **A package's version is the workspace's.** `generate.py` fails when `package.json`, `pom.xml` or `OpenByd.csproj` says otherwise.

## Working in parallel

Give each person or agent a worktree and a branch of their own, next to this checkout (`git worktree add ../openbyd-wt/<name> -b <branch>`), not in a temporary directory. Each worktree has its own `target/` and `.venv`, so builds do not block each other. Remove the worktree when its branch is merged.

One coordinator hands out the work, merges the branches and runs the full verification after each merge. Everyone else follows these rules, which matter most when a checkout is shared:

- **Own your files.** Edit only the files assigned to you. Shared files (`lib.rs`, `mod.rs`, `parity.rs`, the workspace `Cargo.toml`, `parity/framework.py`) are changed only by the coordinator.
- **Format only your own files:** `rustfmt --edition 2024 <your files>`. `cargo fmt --all` rewrites files someone else is editing.
- **Record only your own groups:** always pass group names to `parity/generate.py`.
- **In a shared checkout, use your own build directory and environment:** `CARGO_TARGET_DIR=target/agents/<name>` and a virtual environment at `.venv-<name>`.
- **Add a dependency** with `cargo add -p <crate> <dependency>` and say so in your hand-over.
- **In a shared checkout, do not run git commands that change anything** (`add`, `commit`, `stash`, `checkout`, `reset`). The coordinator commits. In your own worktree, commit to your own branch only.
- **Stop what you started.** Kill only a process whose PID you captured when you started it, never by matching a name or a path.

## Following upstream

When pyBYD moves:

1. Put the new commit in `parity/UPSTREAM_COMMIT` (and its repository in `parity/UPSTREAM_REPO`, if that changes) and install it (`python scripts/setup_worktree.py`).
2. Run `python parity/generate.py` and `python parity/gen_bangcle_vectors.py`. Changed vector files show what upstream changed in existing behaviour.
3. Run `pytest python/tests/test_surface.py`. It fails for every public pyBYD model, endpoint or client method that has no parity entry yet.
4. Run `python bindings/generate.py`. The other languages' types follow the new models; a new client method also needs its lines in `openbyd-host` and `bindings/spec.py`.
5. Port until `cargo test`, `pytest` and the bindings' tests pass. Read the upstream commits (`git log <old>..<new>` in the reference checkout) to see intent, and port their tests too.
6. Anything that changes how a command is sent to a car gets a human review before release.

### Where the pin points

Normally the repository is pyBYD's own and the commit is on its main branch. When openbyd ports pull requests pyBYD has not merged yet, the commit is a merge of pyBYD's main and those pull requests, pushed to a fork as the branch `openbyd-combined`, and `parity/UPSTREAM_REPO` names the fork. Push pyBYD's latest release tag to the fork as well: pyBYD takes its version from the nearest tag and sends it to BYD in `appName`, so without the tag every recorded request differs. Say which pull requests the merge holds in the commit that moves the pin. When pyBYD merges them, move the pin back to a commit on its main and put pyBYD's own URL back in `parity/UPSTREAM_REPO`; the upstream watch does both in the pull request it opens. If pyBYD's main moves while one of them is still open, the upstream watch fails and says so: merge main into `openbyd-combined` and move the pin to the new merge.
