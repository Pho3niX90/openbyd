# openbyd

An unofficial client for the BYD overseas app API, written in Rust, with bindings for Python, TypeScript, Java and Kotlin, and C#.

openbyd is a port of [pyBYD](https://github.com/jkaberg/pyBYD). pyBYD stays the reference: every piece ported here is tested against it, and the pyBYD commit openbyd currently matches is recorded in `parity/UPSTREAM_COMMIT` (fetched from the repository in `parity/UPSTREAM_REPO`, which is a fork while openbyd carries ports of pull requests pyBYD has not merged yet).

This project is not affiliated with, endorsed by or supported by BYD.

## Status

All of pyBYD is ported and compared with pyBYD in the tests. **It has not yet been run against BYD's live service**, so treat it as pre-release, above all for commands that act on a car.

| Part | Crate or module | State |
|---|---|---|
| Envelope cipher | `openbyd-crypto` | Matches pyBYD byte for byte |
| Signing, envelopes, reply models, error codes, command gating, state engine | `openbyd-protocol` | Ported; compared with pyBYD on recorded and random inputs |
| Async client: sessions, reads, commands, MQTT, the car layer | `openbyd-client` | Ported; every request sequence compared with pyBYD's against a script, plus tests over real sockets with a fake server and broker |
| Python package | `openbyd` | `openbyd.Client` and `openbyd.Car` with pyBYD's method names, returning plain dicts |
| TypeScript, Java and Kotlin, C# packages | [`bindings/`](bindings/README.md) | The same client and car, typed: the types are generated from pyBYD's own models and every recorded pyBYD model dump is checked against them. On npm (`openbyd`), Maven Central (`io.github.pho3nix90:openbyd`) and NuGet (`OpenByd`) |
| Command-line tool | `openbyd-cli` | `openbyd login`, `vehicles`, `dump`, `get`, `watch`, `command` ([usage](crates/openbyd-cli/README.md)) |
| Drop-in speed-up for pyBYD | `openbyd.pybyd_accel` | See below |

An audit in the test suite fails if pyBYD has a public model, function, client method or car method that openbyd does not compare against. How openbyd and pyBYD compare on speed and memory is measured in [bench](bench/README.md).

## Use it from Python

```python
import asyncio
import openbyd

async def main():
    async with openbyd.Client(username="you@example.com", password="...") as client:
        await client.login()
        for vehicle in await client.get_vehicles():
            realtime = await client.get_vehicle_realtime(vehicle["vin"])
            print(vehicle["vin"], realtime["elec_percent"])

asyncio.run(main())
```

Methods and arguments are pyBYD's. Results are plain dicts shaped like pyBYD's `model_dump(mode="json")`, and errors are raised as pyBYD's exception classes (`openbyd.BydApiError` and its subclasses, with `code` and `endpoint`).

## Use it from Rust

```rust
use openbyd_client::{client::BydClient, http::HttpPool};
use openbyd_protocol::config::BydConfig;

let pool = HttpPool::new(); // one per process, shared by every client
let client = BydClient::connect(BydConfig::new("you@example.com", "..."), &pool);
client.login().await?;
for vehicle in client.get_vehicles().await? {
    let realtime = client.get_vehicle_realtime(&vehicle.vin, Default::default()).await?;
    println!("{} {:?}", vehicle.vin, realtime.elec_percent);
}
```

## Use it from TypeScript, Java, Kotlin or C#

These three packages share one layer over the Rust client and a typed layer generated for each language ([how](bindings/README.md)). Methods are pyBYD's in the language's own case, results are pyBYD's models, and errors are pyBYD's exception classes.

TypeScript or JavaScript ([`bindings/node`](bindings/node/README.md)):

```ts
import { Client } from "openbyd";

const client = new Client({ username: "you@example.com", password: "..." });
await client.login();
for (const vehicle of await client.getVehicles()) {
  const realtime = await client.getVehicleRealtime(vehicle.vin);
  console.log(vehicle.vin, realtime.elec_percent);
}
client.close();
```

Java or Kotlin ([`bindings/jvm`](bindings/jvm/README.md)):

```java
try (Client client = new Client(new BydConfig("you@example.com", "..."))) {
    client.login().get();
    for (Vehicle vehicle : client.getVehicles().get()) {
        VehicleRealtimeData realtime = client.getVehicleRealtime(vehicle.vin()).get();
        System.out.println(vehicle.vin() + " " + realtime.elecPercent());
    }
}
```

C# ([`bindings/dotnet`](bindings/dotnet/README.md)):

```csharp
using var client = new Client(new BydConfig { Username = "you@example.com", Password = "..." });
await client.LoginAsync();
foreach (var vehicle in await client.GetVehiclesAsync())
{
    var realtime = await client.GetVehicleRealtimeAsync(vehicle.Vin);
    Console.WriteLine($"{vehicle.Vin} {realtime.ElecPercent}");
}
```

## Examples

[`examples/`](examples/README.md) has the same small program in Python, TypeScript, Java, Kotlin, C# and Rust: it logs in, lists the cars and reads each one's battery, range and position. Run it with your BYD account, or without one against openbyd's fake BYD server.

## Speed up pyBYD today

pyBYD encrypts every request and decrypts every reply with a table-driven cipher written in Python. Up to pyBYD 0.0.85 a 2 KB request and reply cost it about 130 ms of CPU, during which the event loop is blocked. Later versions fold the cipher's tables when they load, which brings that down to a millisecond or two. openbyd does the same work in under half a millisecond and releases the GIL while it runs.

```python
from openbyd import pybyd_accel

pybyd_accel.install()  # call once, before creating a BydClient
```

`install()` returns `True` when pyBYD is using the Rust cipher. It first checks that pyBYD's tables are the ones built into openbyd and that both ciphers give the same answer on a self-test. If either check fails it changes nothing and returns `False`. A client given its own table file keeps using pyBYD's code.

## Use the cipher directly

Python:

```python
import openbyd

envelope = openbyd.encode_envelope('{"hello":"world"}')
plaintext = openbyd.decode_envelope(envelope)
```

Rust:

```rust
let envelope = openbyd_crypto::encode_envelope(br#"{"hello":"world"}"#);
let plaintext = openbyd_crypto::decode_envelope(&envelope)?;
```

## Build from source

You need a Rust toolchain and Python 3.11 or newer.

```sh
python scripts/setup_worktree.py
```

It makes `.venv` with the build and test tools, pyBYD at the pinned commit, and the built extension.

## Tests

```sh
cargo test -p openbyd-crypto   # Rust, against vectors recorded from pyBYD
pytest                         # Python bindings, same vectors
```

With pyBYD installed, `pytest` also compares openbyd against it on random inputs, and checks that the recorded vectors are still what pyBYD produces:

```sh
pip install "pybyd @ git+$(cat parity/UPSTREAM_REPO)@$(cat parity/UPSTREAM_COMMIT)"
pytest
```

To follow upstream, change `parity/UPSTREAM_COMMIT`, reinstall pyBYD, and run `python parity/gen_bangcle_vectors.py`. Any test that then fails marks behaviour that changed upstream.

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) first. The rules for working on the code, for people and for coding agents, are in [AGENTS.md](AGENTS.md), and the rest is indexed in [docs](docs/README.md).

## Credits

- [pyBYD](https://github.com/jkaberg/pyBYD) by Joel Kåberg and contributors, which this project ports.
- [Niek/BYD-re](https://github.com/Niek/BYD-re), the reverse-engineering work pyBYD builds on.

## Licence

MIT. See [LICENSE](LICENSE).
