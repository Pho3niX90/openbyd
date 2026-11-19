---
name: port-pybyd
description: Port a pyBYD function, model or `_api` flow to openbyd and prove it matches pyBYD. Use when adding or changing anything ported from pyBYD, including work on an upstream-watch pull request. Use debug-parity when a comparison already fails.
---

# Port from pyBYD

A port is done when openbyd answers the way pyBYD does on recorded cases and on random ones. The rules are in [AGENTS.md](../../../AGENTS.md) and [docs/parity.md](../../../docs/parity.md). This is the procedure.

## Before you start

- Read the Python source at the pinned commit, not a newer one: `../pybyd-ref/src/pybyd/`, checked out at `parity/UPSTREAM_COMMIT`. Clone it as [AGENTS.md](../../../AGENTS.md#setup) shows when it is missing.
- Confirm the same commit is installed: `pip freeze` shows `pybyd @ git+...@<commit>`. Vectors recorded from another commit are wrong and nothing warns you.
- Find the call name the surface audit expects: `python parity/surface.py`.
- Port pyBYD's own tests for the function too. They show which inputs upstream cared about.

## Pick the kind

| pyBYD code | Where it goes | Read |
|---|---|---|
| A plain function or method (`def`) | The module of `openbyd-protocol/src` that mirrors the pyBYD file | The steps below |
| A pydantic model or enum (`models/*.py`) | `openbyd-protocol/src/models/<file>.rs` | [docs/porting-models.md](../../../docs/porting-models.md) |
| A flow (`async def` in `_api/*.py`, or `_mqtt.fetch_mqtt_bootstrap`) | `openbyd-client/src/api/<file>.rs` | [docs/porting-api-flows.md](../../../docs/porting-api-flows.md) |

A function that both computes and waits is split: the pure part goes in the protocol crate and takes the time and any random value as arguments, and the flow in the client crate calls it.

## Port a plain function

1. Write the Rust function in the module that mirrors the pyBYD file, with pyBYD's name. Name the pyBYD file in the module's first doc line. `openbyd-protocol` never reads the clock or a random source.
2. Add an arm to that module's `parity_call` under the name `"<module>.<function>"`. It takes its arguments as a JSON object and returns JSON. See `hashing.rs`.
3. In `parity/groups/<module>.py`, register an oracle for the name that calls the pyBYD function, a `recorded` source of fixed cases and a `fuzz` source of random ones. See `parity/groups/hashing.py`. Where pyBYD reads the clock or `secrets`, the oracle patches them and passes the same values on as arguments.
4. Record pyBYD's answers for your group only: `python parity/generate.py <group>`.
5. Rebuild and compare until both sides pass:

   ```sh
   cargo test -p openbyd-protocol
   python parity/dev_install.py
   pytest python/tests/test_parity.py -k <group>
   ```

## Write cases that can fail

Well-formed input proves little. Reach for what pyBYD handles by accident:

- empty values, missing keys and `null`
- the wrong type: a number where a string is expected, a list where an object is
- sentinels: `""`, `"--"`, `-1`, `NaN`
- numbers as strings, with spaces, signs and exponents
- non-ASCII text and very large values
- every error class the function can raise

Put the cases you thought of in the recorded source and make the fuzz source produce the same shapes at random.

## When pyBYD looks wrong

Port the behaviour as it is and say so in a one-line comment. Never change an oracle, drop a case or edit a vector to get a pass. If a value cannot be represented in Rust, see the representation section of [docs/porting-models.md](../../../docs/porting-models.md) before skipping anything.

## Finish

Walk "Done means every layer" in [AGENTS.md](../../../AGENTS.md#done-means-every-layer) and report which entries applied. Then run a longer random comparison with a seed of your own:

```sh
python parity/generate.py --check
OPENBYD_FUZZ=5000 OPENBYD_PARITY_SEED=<any word> pytest python/tests/test_parity.py -k <group>
```
