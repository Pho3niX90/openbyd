# Contributing

openbyd is a port of [pyBYD](https://github.com/jkaberg/pyBYD). That decides most of what belongs here: openbyd follows pyBYD and does not get ahead of it. The one exception is a pull request already open on pyBYD, which openbyd may carry until pyBYD decides on it.

It is not affiliated with, endorsed by or supported by BYD.

## What belongs here

- **A difference from pyBYD.** openbyd and pyBYD, at the commit in `parity/UPSTREAM_COMMIT`, give different answers for the same input. This is the most useful report there is. Include the call, the arguments and both answers.
- **A port of something pyBYD has and openbyd does not**, including the work on a pull request opened by the upstream watch.
- **Bindings, packaging, performance and documentation.**

## What belongs upstream

A new endpoint, a new model field, support for another car, or a fix for behaviour that pyBYD has too belongs in pyBYD first. openbyd picks it up when its pin moves. Open it there and link it here if you like.

## Rules for a pull request

The full rules are in [AGENTS.md](AGENTS.md). They apply to people and to coding agents alike.

<a id="parity"></a>

### It matches pyBYD, and a test says so

Every ported function is reachable by a parity call and compared with pyBYD, on recorded cases and on random ones. A port without this is not done. Where pyBYD's behaviour looks like a bug, port the bug and note it in a comment. Never change an oracle or a recorded vector to make a test pass. See [docs/parity.md](docs/parity.md).

<a id="one-problem"></a>

### One problem per pull request

Fix one problem, with every change that fix needs across the crates, the bindings, the tests and the docs. Cleanup and a second fix go in their own pull requests.

<a id="verification"></a>

### Show that it works

Say what you ran and what you saw: which parity groups, and the seed of your random run. "Tests pass" is not evidence.

<a id="no-real-data"></a>

### No real data

The repository is public. Never include a real VIN, account name, token, location or plate in code, tests, vectors, an issue or a pull request. Use `TESTVIN0000000001`, `user@example.com` and coordinates such as `52.0, 4.0`. Scrub a captured reply before you paste it anywhere.

<a id="commands"></a>

### Changes to commands get a second look

A change to how a command is sent to a car, such as unlocking, climate or windows, is reviewed by a person before it is released. Say so in the pull request when yours is one.

## Reporting a bug

Use the bug report form. Say which openbyd version you run, what you called, what came back and what pyBYD gives for the same input if you can check. Remove identifying values first.

Report a security problem privately. See the [security policy](.github/SECURITY.md).

## Setup

See [Setup](AGENTS.md#setup) and [Verifying](AGENTS.md#verifying) in `AGENTS.md`.
