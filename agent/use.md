# Firestore in Rust · fjell-lib-firestore 0.1.0-alpha.1

A document write needs a clear precondition. Creating an address and replacing an observed document protect against different failures.

## Check the fit

A local representation test needs no hosted Firestore project.

An emulator can exercise data operations. Production IAM, indexes, composite query costs and service contention still need separate verification.

## Locate the implementation

Use Cargo.lock and cargo metadata to locate the selected crate source. Check the Git revision and active features, including transitive features. The expected entry in the distributed project is `AGENTS.md`. If an older artifact has no guide, compare the version and revision with the [reference checkout](https://github.com/fjellgrunn/rust-lib-firestore/tree/a88a1b828226c6e729f90bbbef45ca0c00f1308a). Use the matching guide as an external reference.

This source preview uses pinned Git revisions. Check the exact commit before relying on an API or feature.

## Start with the public surface

`Firestore`

Supply a route and a test transport closure. Inspect the document name and HTTP preconditions on the request. Return a changed update time from the fixture and exercise the conflict path before trying an emulator.

Find the relevant definitions in [the source map](api.md). Inspect [the source example or test](https://github.com/fjellgrunn/rust-lib-firestore/blob/a88a1b828226c6e729f90bbbef45ca0c00f1308a/tests/contract.rs) for concrete argument shapes. Confirm imports with the package's own exports. Avoid paths inside an implementation just because an example can reach them from its source checkout.

## Ask for a bounded change

Use an emulator and an empty namespace. Create a root record and a child, then read both. Keep the child's complete key and observed document version.

Keep application policy separate from what a library demonstrates. A second client can read the committed values and the child remains associated with its original owner. Confirm the counterexample in [the verification guide](verify.md) before enabling the change.

## Give the agent a starting point

In a project-aware coding tool such as Claude Code, point to the exact installed directory. In ChatGPT, share the contract file, public declarations or cited test, and a small synthetic input. Omit customer data and credentials. Without a runner, ask for a test and label its result as predicted.

> Read the installed fjell-lib-firestore manifest and FJELL_AGENT.json or the attached copies. State the revision and one reason to skip this dependency. Use an emulator and an empty namespace. Create a root record and a child, then read both. Keep the child's complete key and observed document version. First propose a failing check. Race creates with different payloads and then replay an obsolete change. Check that the loser cannot overwrite the winner. State which condition the adapter actually enforces. Use only synthetic data. Ask before any external write or new service. Separate predictions from tests you actually ran. Return the emulator version, precondition used, winner readback and any missing live-service evidence.

[Read the machine contract](../FJELL_AGENT.json) · [Open the workflow](SKILL.md)
