# Using fjell-lib-firestore 0.1.0-alpha.1 with an agent

A document write needs a clear precondition. Creating an address and replacing an observed document protect against different failures.

**Read first.** Open [FJELL_AGENT.json](FJELL_AGENT.json) beside this file. Check `distribution` against the application before selecting `Firestore`. This source preview uses pinned Git revisions. Check the exact commit before relying on an API or feature.

Supply a route and a test transport closure. Inspect the document name and HTTP preconditions on the request. Return a changed update time from the fixture and exercise the conflict path before trying an emulator.

**Skip it when appropriate.** A local representation test needs no hosted Firestore project.

**First test.** Race creates with different payloads and then replay an obsolete change. Check that the loser cannot overwrite the winner. State which condition the adapter actually enforces.

Choose the [API references](agent/api.md), [integration guide](agent/use.md), [verification steps](agent/verify.md) or [task instructions](agent/SKILL.md). Use the source instructions only in a matching checkout. This guidance grants no access or permission to change a service.

---

## Working in the source repository

The following project notes apply to the source checkout. Some commands and links refer to tests or tools omitted from installed packages. Check the cited revision before comparing results.

# Fjell lib-firestore for Rust

Work in `src/lib.rs` and its tests. Keep changes within this component. Keep create-only and conditional write behavior. Preserve document scope and complete typed keys.

Read [the playbooks](docs/playbooks.md) and the public API in [README.md](README.md).
Use Rust 1.89+. Keep direct Fjell dependencies pinned to reviewed commits. Do not
introduce a dependency on the integration package or reach into a sibling working tree.
Exercise failure paths with synthetic data in a disposable environment. Keep credentials
and real customer data out of code, fixtures, logs and test output.

Add a failing regression for the smallest relevant input, implement the fix and run
the commands below. Report revisions, enabled features, backend versions, skipped
checks and residual risks. Publishing and deployments are separate tasks.

```sh
cargo fmt --check
cargo clippy --locked --all-features --all-targets -- -D warnings
cargo test --locked --all-features
cargo package --locked --list
```
