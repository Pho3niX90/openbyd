# Examples

One program, written in each language openbyd supports. It logs in, lists the account's cars and reads each one's battery, range, odometer and position. It only reads: it sends no command to a car.

| Language | Program |
|---|---|
| Python | [`python/quickstart.py`](python/quickstart.py) |
| TypeScript | [`node/quickstart.ts`](node/quickstart.ts) |
| Java | [`jvm/src/main/java/example/Quickstart.java`](jvm/src/main/java/example/Quickstart.java) |
| Kotlin | [`jvm/src/main/kotlin/example/QuickstartKotlin.kt`](jvm/src/main/kotlin/example/QuickstartKotlin.kt) |
| C# | [`dotnet/Program.cs`](dotnet/Program.cs) |
| Rust | [`../crates/openbyd-client/examples/quickstart.rs`](../crates/openbyd-client/examples/quickstart.rs) |

For the command line, see the [`openbyd` tool](../crates/openbyd-cli/README.md).

## Two ways to run them

**With your BYD account.** Set these, then run the program as shown below:

| Variable | |
|---|---|
| `BYD_USERNAME` | The account's email address |
| `BYD_PASSWORD` | Its password |
| `BYD_COUNTRY` | Optional. The account's country code, `NL` when not set |

openbyd has not been run against BYD's live service yet (see the [status](../README.md#status)).

**Without an account.** Leave `BYD_USERNAME` unset and the program starts openbyd's fake BYD server on 127.0.0.1, with one demo car, and talks to that instead. Everything else is the same: real logins, signed and encrypted requests, and pyBYD's models in the replies. The fake server is only in development builds of openbyd (the cargo feature `testing`), not in the released packages, so build it first as each section says.

Either way the output looks like this:

```text
BYD_USERNAME is not set: using the fake BYD server.
1 vehicle(s)

TESTVIN0000000001  SEALION 7
  battery   78 %
  range     412 km
  odometer  12345 km
  position  52, 4
```

The commands below run from the repository's root unless they say otherwise.

## Python

```sh
python parity/dev_install.py          # openbyd with the fake server, into the current environment
python examples/python/quickstart.py
```

With your account, `pip install openbyd` is enough.

## TypeScript

Node.js 22 or later.

```sh
cd bindings/node
npm install
npm run build:native -- --testing     # the add-on, with the fake server
npm run build
cd ../../examples/node
npm install
npm start
```

The example uses the package in `bindings/node`. Outside this repository, replace its `openbyd` dependency in `package.json` with a version from npm (`npm install openbyd`).

## Java and Kotlin

Java 17 or later and Maven.

```sh
cargo build -p openbyd-capi --features testing   # the C library, with the fake server, in target/debug
mvn -f bindings/jvm/pom.xml install -DskipTests  # this repository's package, into your local Maven repository
cd examples/jvm
mvn compile exec:exec                                 # Java
mvn compile exec:exec -Dmain=example.QuickstartKotlinKt   # Kotlin
```

`exec:exec` tells JNA to look for the C library in `target/debug` first (`-Dopenbyd.native.dir=...` names another directory). The jar and the C library must come from the same version of openbyd, so with the library from `target/debug`, install the repository's package rather than using the one from Maven Central. The released jar carries its own C library, without the fake server, which JNA loads when the directory has none.

## C#

.NET 8 or later.

```sh
cargo build -p openbyd-capi --features testing   # the C library, with the fake server, in target/debug
cd examples/dotnet
dotnet run
```

The project references the package in `bindings/dotnet`, which copies the C library from `target/debug` next to the program. Outside this repository, use the released package instead (`dotnet add package OpenByd`), as the comment in `Quickstart.csproj` shows.

## Rust

```sh
cargo run -p openbyd-client --features testing --example quickstart
```

Without `--features testing`, only your account works.
