[![Fjell Firestore · Rust. Document storage.](https://raw.githubusercontent.com/fjellgrunn/.github/852d51c72c2be6148576036a765d66b113c54f45/art/rust-lib-firestore.jpg)](https://getfjell.com/lib-firestore.html?language=rust)

[Field guide](https://getfjell.com/lib-firestore.html?language=rust) · [Diagram](https://getfjell.com/diagrams.html?language=rust#flow-lib-firestore) · [Connections](https://getfjell.com/architecture.html?language=rust#part-lib-firestore) · [Playbook](https://github.com/fjellgrunn/rust-lib-firestore/blob/a88a1b828226c6e729f90bbbef45ca0c00f1308a/docs/playbooks.md) · [For agents](https://getfjell.com/agents.html)

# Fjell lib-firestore for Rust

> Map an Item to a document. Race two creates for the same key and check that the surviving document is complete and belongs to its parent.

**Source preview · Rust 1.89+ · Apache-2.0**

Fjell Items in Firestore with create-only documents and guarded writes.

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
- Related Fjell dependencies in this language — [types](https://github.com/fjellgrunn/rust-types) · [core](https://github.com/fjellgrunn/rust-core) · [validation](https://github.com/fjellgrunn/rust-validation) · [http-api](https://github.com/fjellgrunn/rust-http-api)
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
