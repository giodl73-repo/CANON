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
