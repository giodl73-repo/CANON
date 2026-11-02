# Private identity and continuity workbench

Baseline: canonical `020a1339d9040252ef659584afe6e407430fb115`, already preserved
on `origin/pitfall/use-case-integration-20260829`; private remote default
`a0478cce0d02076da0218ee52529cc9ea8e4be86`. The canonical delta contains existing
PITFALL governance/policy tests and comments, not validator replacements.

Reader task: open/edit a supplied CANON JSON ledger, run the complete existing
`canon_core::validate_document`, inspect every native error/warning and export
its exact findings plus original/current source. Unknown fields retain their
native ignored semantics and are disclosed separately; input is not silently
roundtripped through the typed schema. Passes are structural findings only, not
identity equivalence, historical truth, evidence authentication, consumer
adoption, publisher approval or downstream interpretation.

## Pulses

1. Freeze original source/fixtures/CLI behavior; preserve six baseline native
   tests. Add a bounded standalone native/WASM adapter without editing the
   original core, CLI, workspace manifest/lock, fixtures or tests.
2. Add worker-based local-file/editor flows, native findings and exact downloads,
   original byte custody, malformed/empty/warning/error states, cancellation,
   deadlines/restart, keyboard/mobile use and unavailable-WASM/source fallback.
3. Package a reproducible private authenticated demo artifact, source, license
   scope, dependency/runtime notices and provenance. Rebuild its source outside
   Git, compare full native/WASM/CLI controls, and qualify the actual artifact.
   Only then merge child work and coordinate a separate TRACKER pointer snapshot.

## Access boundary

CANON and its full source/content remain private. Distribution is an
authenticated private GitHub Actions artifact and documented loopback-only local
serving route. No Pages deployment, visibility change or public source/asset
upload is part of this wave. Workflow must fail before uploading if the repo is
no longer private. Owner: `giodl73-repo`. Review triggers: requested public subset,
visibility change, private fixture change or release delivery-contract change.
This plan does not claim an implemented demo or closed publication exception.

Keep the original split MIT/software and CC BY-NC/content grants, attribution and
third-party terms. Use synthetic examples; no native dependency adoption or
consumer semantic fields are introduced. A self-contained demo/source ZIP is a
build artifact, not a new CANON portable-pack or publishing protocol owned by
PEBBLE/FLETCH/PROOF/CROP.

## Validation gates

- `cargo +1.95.0 fmt --all -- --check` and native workspace tests: all six original
  tests retained, including policy boundaries. Original core/CLI/pins/fixtures
  guarded by hashes; freeze native stdout/stderr/exit controls before edits.
- Native/WASM complete response parity and independent original CLI findings
  and parse-error controls, including warning-only, duplicate/empty IDs, unknown
  participants, ignored fields, invalid enums, BOM, trailing JSON and Unicode.
- Adapter byte/string/array/record/report bounds and actual WASM memory cap;
  no arbitrary numeric loop drivers exist in the current typed core.
- Browser own input, edits, original/current distinction, exact findings export,
  stale input/job fences, recovery, keyboard/mobile and source/download fallback.
- Exact private artifact hashes, complete source replay outside Git, original
  notices, and authenticated delivery evidence. No public upload as a shortcut.

Identity Steward: no silent alias merges or new equivalence claims. Continuity
Keeper: native unknown-participant and descriptive event rules stay intact.
Evidence Custodian: references/anchors remain supplied and unverified; native
presence checks do not prove their contents. Consumer Boundary Skeptic: no
interpretation or adoption promotion. Validation Editor: exact native findings,
parse semantics and original fixtures control the browser evidence.
