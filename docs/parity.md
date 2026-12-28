# Parity

openbyd is correct when it answers the way pyBYD does. This page is the contract for how that is checked. The framework's own mechanics are documented in the docstring of `parity/framework.py`.

## How a comparison works

Every ported function has a call name. A call takes its arguments as a JSON object and returns JSON. On the Rust side the name is answered by `openbyd_protocol::parity::call`, or by `openbyd_client::parity::call` for the names the protocol crate does not know. On the Python side an oracle in `parity/groups/<group>.py` runs the pyBYD function on the same arguments.

Each group supplies two kinds of case:

- **Recorded cases** are a fixed list. `parity/generate.py` runs pyBYD on them and writes `crates/<crate>/tests/vectors/<group>.json`. The Rust tests replay that file without Python, so `cargo test` alone catches a regression.
- **Fuzz cases** are random arguments from a seeded generator. `python/tests/test_parity.py` compares openbyd with the installed pyBYD on them. `OPENBYD_FUZZ` sets how many per group (300 by default) and `OPENBYD_PARITY_SEED` the seed.

`crates/openbyd-crypto/tests/vectors/bangcle.json` is the exception: `parity/gen_bangcle_vectors.py` writes it, and it names the pin, so run that script when the pin moves.

CI runs both, then a second random run seeded with the run id. A nightly job runs 50,000 cases per group and opens an issue when one differs.

## Call names

Call names follow the pyBYD file, so the surface audit can work out which ones should exist:

| pyBYD | Call name |
|---|---|
| `_crypto/hashing.py`, `aes.py`, `signing.py` | `hashing.<function>`, `aes.<function>`, `signing.<function>` |
| `_constants.py`, `_redact.py`, `_mqtt.py` | `constants.<function>`, `redact.<function>`, `mqtt.<function>` |
| `config.py`, `session.py` | `config.<Class>`, `session.<method>` |
| `_api/login.py`, `_api/_envelope.py`, `_transport.py` | `envelope.<function>` |
| `_api/_common.py` | `api.common.<function>` |
| `_api/<file>.py` | `api.<file>.<function>` |
| `models/_base.py` | `models.base.<function>` |
| `models/<file>.py` | `models.<file>.<Class>` for a model or enum, `models.<file>.<function>` for a function |
| `_capabilities/<file>.py` | `capabilities.<file>.<name>` |
| `_state_engine.py`, `_validators.py` | `state.<name>` |

A model call takes `{"raw": ..., "context": ...}` and returns `{"dump": ..., "properties": ...}`: the `model_dump(mode="json")` and the value of every `@property` on the class.

Functions that do I/O (`async def`) are ported in `openbyd-client` under the same call names and compared by trace. See [Porting an `_api` function](porting-api-flows.md).

## Rules

- **Errors.** When pyBYD raises, openbyd must fail with a `ParityError` whose `kind` is the Python exception's class name (`"BydCryptoError"`, `"ValidationError"`, `"ValueError"`, ...). Wording is not compared. A different class is a failure.
- **Outputs are compared exactly**, including `1` against `1.0`, key order where pyBYD's output is ordered, and `null` against a missing key.
- **Determinism.** Where pyBYD reads the clock or `secrets`, the oracle patches them and passes the same values to openbyd as arguments.
- **Cases must reach the awkward inputs:** empty values, missing keys, wrong types, sentinels (`""`, `"--"`, `-1`, `NaN`), numbers as strings, non-ASCII text, very large values. Fuzz sources should generate these on purpose, not only well-formed data.
- **Never weaken an oracle to make a test pass.** If pyBYD's behaviour looks like a bug, port the bug and note it in a comment. openbyd follows upstream.
- **An oracle nobody calls is a failure.** Every oracle needs at least one recorded or fuzz case.

## The surface audit

`parity/surface.py` walks the installed pyBYD and lists every public symbol that needs a parity call. `python/tests/test_surface.py` compares that list with the registered oracles. A pyBYD module that matches no naming rule stops the audit, so a new upstream module cannot be missed silently.

By default the audit reports a gap and skips. `OPENBYD_SURFACE_STRICT=1` makes it fail instead, and CI sets it: the port is complete, and a gap means pyBYD has something new.

A symbol that is out of scope on purpose goes in `parity/surface_exceptions.py` with its reason. The audit fails when an entry there is no longer needed.

## Where openbyd cannot represent a value

openbyd's integers are `i64` and Python's are unbounded. The cases where that matters, and how the test groups skip them, are in [Porting a pyBYD model](porting-models.md).
