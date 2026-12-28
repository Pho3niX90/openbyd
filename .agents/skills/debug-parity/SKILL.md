---
name: debug-parity
description: Find out why openbyd and pyBYD disagree, from a failing recorded vector, random comparison, flow trace or nightly parity issue, and fix the Rust side. Use when a parity test fails. Use port-pybyd to port something new.
---

# Debug a parity failure

pyBYD's answer is the right one. The work is to find where the Rust takes a different branch, not to make the test pass.

## 1. Check what you are comparing

Most false alarms are a stale build or the wrong pyBYD.

- `pip freeze` shows `pybyd @ git+...@<the commit in parity/UPSTREAM_COMMIT>`. If it does not, run `python scripts/setup_worktree.py`.
- The extension is built from your current source: `python parity/dev_install.py`. `pytest` tests the installed build, not the tree.

## 2. Read which test failed

| Test | What it means |
|---|---|
| `recorded_vectors_match_pybyd` (`cargo test`) | The Rust answer differs from a recorded pyBYD answer. It prints the group, case number, call and arguments. |
| `test_recorded_vectors_are_current[<group>]` | The vector file is not what the installed pyBYD answers now. Either the group's recorded cases changed and were not re-recorded, or pyBYD is at another commit. No Rust is involved. |
| `test_recorded_cases_agree[<group>]`, `test_random_cases_agree[<group>]` | openbyd and the installed pyBYD differ. It prints the call, the arguments and both answers for the first ten cases. |
| `test_every_oracle_has_a_case` | An oracle has no recorded or fuzz case. Add one. |
| `test_pybyd_parity.py` | The cipher differs, or `bangcle.json` was recorded at another pin. After a pin move, run `python parity/gen_bangcle_vectors.py`. |
| `test_surface.py` | A public pyBYD symbol has no parity call, or an entry in `parity/surface_exceptions.py` is stale. |

A random failure from CI or the nightly run names its seed. Reproduce it with the same values:

```sh
OPENBYD_FUZZ=<count> OPENBYD_PARITY_SEED=<seed> pytest python/tests/test_parity.py -k <group>
```

## 3. Reduce it to one case

Run from the repository root with the call and arguments the failure printed:

```python
import json
from parity.framework import load_groups, openbyd_answer

call = "<call>"
args = json.loads(r"""<args>""")
print(load_groups()["<group>"].answer(call, args))   # pyBYD
print(openbyd_answer(call, args))                    # openbyd
```

Shrink the arguments until removing anything more makes the two agree. The piece that is left names the branch.

For a flow, the answer is a trace. Read it in the order given in [Reading a trace mismatch](../../../docs/porting-api-flows.md#reading-a-trace-mismatch).

## 4. Find the branch in pyBYD

Open the function in `../pybyd-ref/src/pybyd/` at the pinned commit and follow the reduced input through it by hand. The usual differences between Python and Rust:

- **Number types.** `1` and `1.0` are different answers. So are `True` and `1`.
- **Missing against `null`.** A key that is absent and a key that is `None` take different paths in pydantic and in `dict.get`.
- **Truthiness.** `if value:` is false for `0`, `0.0`, `""`, `[]` and `{}`, not only for `None`.
- **Lenient parsing.** `int()` and `float()` accept surrounding whitespace, a sign, underscores between digits, and for `float` also `"nan"`, `"inf"` and exponents. `str.strip()` removes Unicode whitespace.
- **Rounding and printing.** `round()` rounds halves to even, and a float prints as its shortest round-trip form.
- **Order.** A dict keeps insertion order, so the order keys are written is part of the answer, and of anything signed over it.
- **Which error.** The class comes from the innermost call that raised, and an `except` higher up may turn it into another.
- **Clock and randomness.** A read or a draw in a different place changes every signed field after it.

Pydantic's coercion rules are tabled in [docs/porting-models.md](../../../docs/porting-models.md).

## 5. Fix the Rust, keep the case

- Change the Rust so it takes pyBYD's branch. If pyBYD's answer looks like a bug, it is still the answer: port it and say so in a one-line comment.
- Add the reduced case to the group's recorded source, so `cargo test` replays it from now on, and re-record that group only: `python parity/generate.py <group>`.
- Look for the same mistake in the functions beside it. A wrong coercion is rarely wrong in one place.
- Rerun the group with a different seed before you call it fixed.

## When the oracle is the problem

Sometimes the oracle is what is wrong: it calls pyBYD differently from how pyBYD's own callers do, or it patches the clock in the wrong place. Changing an oracle changes what correct means, so say what you found and get the maintainer's agreement first. Never loosen one, drop a case or edit a vector by hand to get a pass.
