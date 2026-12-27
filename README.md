# fjell-lib-firestore · Rust

Read and write documents over Firestore REST. A conditional commit uses the document update time to reject a concurrent change.

[Source preview 0.1.0-alpha.1](https://github.com/fjellgrunn/rust-lib-firestore/tree/a88a1b828226c6e729f90bbbef45ca0c00f1308a) · [Tests](tests) · [Integration checks](docs/playbooks.md)

## Guard a document update

Keep the complete key in the document path. Read the current Item, replace it only if its value still matches the expected snapshot and check the stored key on return. Retryable transaction handlers must avoid external side effects.

**Public API** · `Firestore`

## Install in an application

Use Rust 1.89 or later with Git. Add this line under `[dependencies]` in `Cargo.toml`.

```toml
fjell-lib-firestore = { git = "https://github.com/fjellgrunn/rust-lib-firestore", rev = "a88a1b828226c6e729f90bbbef45ca0c00f1308a" }
```

[API reference](https://getfjell.com/lib-firestore.html?language=rust) · [Diagram](https://getfjell.com/diagrams.html?language=rust#flow-lib-firestore) · [Dependencies](https://getfjell.com/architecture.html?language=rust#part-lib-firestore)

## Implementation details

A document path combines a dedicated prefix and a validated root-first route.
Each Item is a separate document with its complete key and a JSON-compatible field map.
The Python adapter compares inside an SDK transaction. The Rust adapter uses a document
update time as a precondition. Their wire format uses ISO string event times.
Choose one ID type per route. Plan for Firestore field limits and avoid nested arrays.
Removing a parent does not remove subcollections.

## Try this checkout

```sh
cargo test --locked --all-features
```

Use `Firestore::new(project, namespace, route, send)?` with the Reader and Store traits.
Use the default database in a project with a standard lowercase project ID.

The transport implements `FnMut(http::Request<Vec<u8>>) -> fjell_types::Result<http::Response<Vec<u8>>>`.
The adapter supplies the method, relative URI, content type and body. The application
binds requests to `https://firestore.googleapis.com`, attaches a scoped credential,
checks TLS, disables redirects, bounds time and size, and returns the original status.
Do not copy a token into logs. An interrupted write requires reconciliation.
[The test transport](tests/support/mod.rs) accepts only a local emulator and no credentials.

## Component boundary

- Cargo crate `fjell-lib-firestore` exposes `fjell_lib_firestore`. See the [implementation](src/lib.rs) and [contract tests](tests).
- Related libraries · [types](https://github.com/fjellgrunn/rust-types) · [core](https://github.com/fjellgrunn/rust-core) · [validation](https://github.com/fjellgrunn/rust-validation) · [http-api](https://github.com/fjellgrunn/rust-http-api)
- The [component guide](https://getfjell.com/lib-firestore.html) compares roles across languages. The [Rust integration repository](https://github.com/fjellgrunn/rust) assembles the components.
- Use the checkout with Git available. Source dependencies, when present, use reviewed Git revisions. This preview has no package-registry release.

[Agent instructions](AGENTS.md) · [Playbooks](docs/playbooks.md) · [Implementation status](https://getfjell.com/languages.html#row-lib-firestore)

## Test with an isolated emulator

On Linux with Docker, Bash, curl and sha256sum, run the same test used in CI.

```sh
bash tests/with-emulator.sh cargo test --locked --all-features -- --include-ignored
```

The script starts a pinned, disposable emulator on loopback port 8787,
runs the tests and stops that container. Reserve the port before starting. No
cloud credentials are needed. The regular offline tests omit the emulator exercise.
An emulator cannot establish live IAM, quota or production consistency behavior.
