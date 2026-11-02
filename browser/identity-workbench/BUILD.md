# Private identity workbench core

Status: native/WASM core qualified locally. The editor, browser task/recovery
suite, complete demo/source/notices packaging and authenticated artifact
delivery qualification are still open. This is not a public Pages release or a
closed publication exception.

Use Rust 1.95.0 with the `wasm32-unknown-unknown` target, Python 3.11+, Node.js 22+
and `wasm-bindgen-cli` exactly 0.2.127. From the repository root:

```sh
cargo +1.95.0 test --workspace --locked
cargo +1.95.0 test --manifest-path browser/identity-workbench/Cargo.toml --all-targets --locked
cargo +1.95.0 clippy --manifest-path browser/identity-workbench/Cargo.toml --all-targets --locked --no-deps -- -D warnings
python browser/identity-workbench/build-core.py --bindgen /path/to/wasm-bindgen
```

Set `CARGO_TARGET_DIR` to reuse a build cache. Generated bindings and controls
stay in ignored `.cache/`; neither the core nor the CLI is replaced. The request
is `{"document":"<original CANON JSON text>"}`. The native control binary reads
that request from stdin; `evaluate` receives the same string in WASM.

The core builder guards fourteen original source/fixture/pin/license entries and
the frozen 35-case CLI control file. All shared native dependency versions are
retained in the standalone browser lockfile. It compares complete reports with
original native findings or exact parse-error debug strings and replays all
original stdout/stderr/exit controls. It then executes the actual compiled WASM,
compares those 35 whole responses, and checks seven resource-refusal responses
including the oversized complete-report path. The actual module memory maximum
is checked as 64 MiB. No cross-platform binary identity is claimed.

The native CLI uses exit 1 for both findings with errors and parse failures.
Distinguish its structured stdout from stderr; exit code alone is insufficient.
Warning-only findings remain native warnings with no native errors. Unknown
schema metadata remains ignored by the native deserializer and is separately
listed through `serde_ignored`; the supplied document is not reconstructed or
normalized. Findings exports preserve the exact Rust serialization.

Browser admission is additional to native validity: 256 KiB document, 1 MiB
request, 256 entities/events, 1,024 aliases/notes, 2,048 participants, 4,096
evidence references, identifiers up to 256 UTF-8 bytes, other strings up to 16 KiB,
and complete reports up to 2 MiB. Ignored metadata has its own count/path budget.
Refusals do not export partial findings or adjudicate oversized native documents.

Distribution remains private and requires CANON repository access. The workflow
fails if the repository is no longer private and has no Pages deployment or
public-upload permissions. Its current qualification artifact contains the core
checks, not a completed browser demo. Keep original split licenses and source
access boundaries; see the wave plan for the remaining private delivery gates.
