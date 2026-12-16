# CANON project integration

Follow the [portfolio project-hosting standard](https://github.com/giodl73-repo/giodl73-repo/blob/main/docs/project-hosting-standard.md). Keep the [index](projects/README.md), [catalog data](projects/catalog.json), and [review roles](.roles/ROLE.md) in sync.

CANON owns stable identity, aliases, evidence references, and continuity. Each named project owns the meaning, validation, and examples of its domain records. Consumers own interpretation and product policy. MUNDUS remains a separate discovery registry.

Import exact tracked source snapshots with their original notices. Public workbenches need a source-only rebuild, dependency notices, fixture custody review, and a verified browser route before catalog registration. Owner-only artifacts remain subject to their original custody rules.

Record the exact source revision, validated command and result, and outstanding evidence before retiring a project.

## Public workbenches

Build the public site from a clean committed revision with Rust 1.95.0, the
wasm32-unknown-unknown target, Rust runtime notices and wasm-bindgen 0.2.127.
Each standalone checkout reuses its original native/WASM comparison and
packaging checks. The public site includes pinned source archives, synthetic
examples, licenses, and build receipts.

    python scripts/build-public-workbenches.py --bindgen /path/to/wasm-bindgen --output target/public

The public Pages workflow serves the staged files only after the browser check
loads each engine, validates its example, verifies download links and compares
the downloaded report with the displayed result. Use separate private delivery
for owner-only artifacts.

### Workbench acceptance

Apply [CHARTER's workbench contract](https://github.com/giodl73-repo/CHARTER/blob/main/contracts/workbenches.md)
to CANON and its domain workbenches. Record the public entry points, fixture,
expected native findings, source tree, build receipt, commands, observed
results, and remaining checks in the project's acceptance record.

- Open the launcher and standalone route at mobile width. Reach the check
  by keyboard, observe that the engine starts, and validate a public fixture.
- Change the input to a known failure fixture. Verify stale report controls
  disable, inspect the expected native finding, and restore the valid input.
- Compare the downloaded report with the displayed native result. Keep
  structural findings within the owning record schema and preserve the
  project's custody and interpretation boundaries.

[FLORA's acceptance record](projects/acceptance/flora.md) demonstrates the
workflow. For a source-only project, record the equivalent validation or
artifact inspection using its documented fixture and entry point.

The public build receipt at each workbench's `build.json` pins its CANON
commit and source tree and records SHA-256 hashes for the source ZIP and
every declared runtime file. The release browser check compares the served
bytes against those hashes.
