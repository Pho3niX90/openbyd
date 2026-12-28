# Porting an `_api` function

pyBYD's `_api/<file>.py` functions are `async def`s that build a request, post it, and interpret the reply; some loop with sleeps and retries. Each is ported 1:1 as an `async fn` in `crates/openbyd-client/src/api/<file>.rs` with the same name, generic over `Env`:

```rust
pub async fn fetch_gps_endpoint<E: Env>(
    cx: Context<'_, E>,          // pyBYD's config, session and transport
    endpoint: &str,
    vin: &str,
    request_serial: Option<&str>,
) -> Result<(Value, Option<String>), Error>
```

`Env` (`env.rs`) is everything a flow may touch: `now_ms()` (`int(time.time() * 1000)`), `monotonic()`, `random_bytes()` (`secrets.token_hex(16)`), `sleep(seconds)` and `post_secure(endpoint, outer)` (`SecureTransport.post_secure`). Read the clock and draw random values where pyBYD does: call `env.now_ms()` wherever pyBYD calls `time.time()`. The session is shared by reference; change its guest state only with `Session::set_guest` and `Session::settle_user_type`. Request building, signing and code mapping are pure and live in `openbyd-protocol` (`build_inner_base`, `build_token_outer_envelope`, `handle_token_response`, `raise_for_code`); reuse them, and call `api::common::post_token_json` / `post_vehicle_json` where pyBYD does.

## Steps

1. Write the function in `api/<file>.rs`, replacing the `no_calls!()` stub.
2. Add an arm to that module's `parity_call` that builds a `Scenario` from the arguments, reads the function's own arguments with `scenario.args()` and returns `scenario.run(flow, to_json)`. See `api/gps.rs`.
3. In `parity/groups/api_<file>.py`, create `group = Group("api_<file>", crate="client")` and register the oracle in one line: `flow_oracle(group, "api.<file>.<function>", <pybyd function>)`. Pure helpers of the same file get ordinary oracles.
4. Add recorded scripts and a fuzz source with the builders in `parity/api_support.py`: `scenario(...)`, `ok_reply(session, data)`, `error_reply(code)`, `sealed_reply`, `raw_reply`, `transport_error(status)`. `vehicle_scripts(endpoint, ok)` walks every branch of the guest retry; `random_vehicle_script` and `random_reply` vary replies (success, every code, wrong shapes, non-object replies, transport errors, guest and owner). Cover every code the function maps and every way out of its loops. See `parity/groups/api_gps.py`.
5. `python parity/generate.py api_<file>`, then the tests as usual. The vectors land in `crates/openbyd-client/tests/vectors/`.

`_mqtt.fetch_mqtt_bootstrap` is an `async def` too: it is ported in the client crate as `mqtt.fetch_mqtt_bootstrap` the same way.

## What a flow's parity call takes and returns

It takes `config` and `session` (keyword arguments; give `created_at`), `guest_vins` and `user_type_settled` (the session's guest state before the call), `now_ms`, `seed`, `replies` (the script) and `args` (the function's own arguments; a list for a code set, `[[codes], "ClassName"]` pairs for an `extra_code_map`). It returns the trace:

```json
{
  "steps": [{"post": "/control/getGpsInfo", "outer": {"...": "the complete signed outer payload"}}, {"sleep": 2.0}],
  "result": ["the return value as JSON"],
  "guest_vins": {"TESTVIN0000000001": true},
  "user_type_settled": [["TESTVIN0000000001", "/control/getGpsInfo"]],
  "unused_replies": 0
}
```

On failure `"error": {"class", "code", "endpoint", "status_code"}` replaces `"result"` (`null` where the class has no such attribute; the message is not compared).

## The script both sides run against

pyBYD's side runs the real function with `transport.post_secure` replaced by the script and `time.time`, `time.monotonic`, `secrets.token_hex` and `asyncio.sleep` patched, without an event loop. Both sides follow the same rules:

- the wall clock is `now_ms` plus the total time slept so far, the time replies took included (`now_ms + int(slept * 1000)`; Python's `time.time()` returns it plus half a millisecond, so `int(time.time() * 1000)` is exact); the monotonic clock is `now_ms / 1000 + slept`;
- the n-th random value (from 0) is `MD5("<seed>:<n>")`;
- a reply is `{"reply": <the decoded outer reply>}` or `{"transport_error": {"status_code": ...}}`; `ok_reply` encrypts `respondData` with the session's content key when the case is built, so vectors are self-contained. Either may carry `"took"`, the seconds the request took (`slow_reply`), for a flow that treats a slow answer differently;
- a request with no reply left fails with `ScriptExhausted`, which no pyBYD `except` catches;
- a flow that waits on anything else (a real future) is a test bug, reported as `Stalled`.

## Reading a trace mismatch

The test prints both traces. Compare `steps` first. A different number of posts or sleeps means a branch differs. The same steps with a different `encryData`, `sign` or `checkcode` mean the inner payload differs: its key order, or a clock read or random draw in a different place (`reqTimestamp`, `serviceTime` and the inner `random` and `timeStamp` show which). Then compare `error`, and last `guest_vins` and `user_type_settled`.

To look at one case, call `parity.api_support.run_flow(<pybyd function>, **args)` and `openbyd._native.parity_call(name, json.dumps(args))` with the printed arguments.
