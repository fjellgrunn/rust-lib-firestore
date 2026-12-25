# Verify fjell-lib-firestore 0.1.0-alpha.1

## Reproduce from source

[Baseline 0.1.0-alpha.1 at a88a1b828226](https://github.com/fjellgrunn/rust-lib-firestore/tree/a88a1b828226c6e729f90bbbef45ca0c00f1308a) · [Evidence file](https://github.com/fjellgrunn/rust-lib-firestore/blob/a88a1b828226c6e729f90bbbef45ca0c00f1308a/tests/contract.rs)

Run source checks only from a clean, trusted checkout. An installed package may omit the test suite. Read the test file, fixtures, hooks and service requirements before running any commands. Installation may download dependencies and execute project build steps.

Use Rust 1.89+ and the checked lockfile. Inspect feature flags and ignored cases. Test optional drivers independently. Keep cloud credentials out of the test. Use a disposable emulator and test namespace for any actual write.

```sh
cargo test --locked --test contract
```

## Test the consumer separately

The following is a proposed application exercise. The linked source check covers one part of the problem. It cannot certify the consuming application.

1. Use an emulator and an empty namespace. Create a root record and a child, then read both. Keep the child's complete key and observed document version.
2. **Observe success.** A second client can read the committed values and the child remains associated with its original owner.
3. **Break one assumption.** Race creates with different payloads and then replay an obsolete change. Check that the loser cannot overwrite the winner. State which condition the adapter actually enforces.
4. **Check the boundary.** An emulator can exercise data operations. Production IAM, indexes, composite query costs and service contention still need separate verification.

Start with an assertion that fails for the intended reason. A missing tool, permission failure or skipped case cannot serve as that failure. Restore the correct implementation, repeat both checks and keep the failing fixture in the suite.

## Handoff

Return the emulator version, precondition used, winner readback and any missing live-service evidence.

Record the revision, runtime, command, exit status and skipped services. Separate the observed baseline, the observed application result and what remains unverified. Stop when the version or surface differs from the one reviewed. Request an updated source reference before proceeding.

[Integration](use.md) · [Machine contract](../FJELL_AGENT.json)
