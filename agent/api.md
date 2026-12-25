# Source map · fjell-lib-firestore 0.1.0-alpha.1

Check `fjell-lib-firestore` in Cargo.lock. The default crate name in source is `fjell_lib_firestore`. Check for a local dependency rename in Cargo.toml.

## Start here

- [`Firestore`](https://github.com/fjellgrunn/rust-lib-firestore/blob/a88a1b828226c6e729f90bbbef45ca0c00f1308a/src/lib.rs#L14) · declaration

Supply a route and a test transport closure. Inspect the document name and HTTP preconditions on the request. Return a changed update time from the fixture and exercise the conflict path before trying an emulator.

Use these anchors to inspect the declarations and the relevant examples in a single revision. A file path is a reference for reading source. It does not grant a supported deep import. Confirm argument and return types before editing the caller.

## Read a check before implementing

- [`real_loopback_storage`](https://github.com/fjellgrunn/rust-lib-firestore/blob/a88a1b828226c6e729f90bbbef45ca0c00f1308a/tests/contract.rs#L27)
- [`scope_preconditions_and_access_errors`](https://github.com/fjellgrunn/rust-lib-firestore/blob/a88a1b828226c6e729f90bbbef45ca0c00f1308a/tests/contract.rs#L81)
- [`changed_update_time_blocks_replace_and_delete`](https://github.com/fjellgrunn/rust-lib-firestore/blob/a88a1b828226c6e729f90bbbef45ca0c00f1308a/tests/contract.rs#L125)
- [`reject_truncated_or_misrouted_documents`](https://github.com/fjellgrunn/rust-lib-firestore/blob/a88a1b828226c6e729f90bbbef45ca0c00f1308a/tests/contract.rs#L177)
- [`concurrent_changes_are_preserved_by_the_service`](https://github.com/fjellgrunn/rust-lib-firestore/blob/a88a1b828226c6e729f90bbbef45ca0c00f1308a/tests/contract.rs#L203)

The [reference file](https://github.com/fjellgrunn/rust-lib-firestore/blob/a88a1b828226c6e729f90bbbef45ca0c00f1308a/tests/contract.rs) comes from `a88a1b828226c6e729f90bbbef45ca0c00f1308a`. Its SHA-256 is `644dd580378cf0ffee6917420a7a95807d928d8691594687f94a57fba56dc55c`. Compare the complete file at that commit with the recorded bytes if there is a version discrepancy.

## Catch the wrong result

Race creates with different payloads and then replay an obsolete change. Check that the loser cannot overwrite the winner. State which condition the adapter actually enforces.

[Run the source checks](verify.md) · [Plan an integration](use.md)
