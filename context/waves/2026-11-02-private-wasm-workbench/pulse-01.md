# Pulse 01 — preserve the validator and qualify its WASM adapter

Native baseline: six tests pass at `020a1339`. Original core/CLI/types, tests,
workspace manifest/lock, policy boundaries, five fixtures and the split license
remain unchanged. Fourteen source/fixture/pin/grant entries are hash-guarded;
both original Git hashes and canonical text hashes retain license CRLF custody.

Freeze 35 original CLI inputs/stdout/stderr/exit outcomes twice before edits.
Custody SHA-256:
`68eab2d31b4ba254549e07787a98b8026a811be8ef353e4a8789fa0d0eef7db2`.
The adapter invokes the same `canon_core::validate_document` and `has_errors`,
with native Serde parsing plus an ignored-field observer. Source is not converted
back from the typed schema. Exact findings and parse-error debug strings match
the original CLI across fixtures, every current finding branch, warning-only
cases, invalid enums, BOM/trailing JSON, Unicode and ignored metadata.

Eight adapter tests pass. Actual Node-executed WASM matches all 35 complete native
reports and seven complete admission-refusal reports, including the whole-report
cap without a partial transcript. Strict adapter Clippy, both formatting gates,
original source guard and frozen CLI replay pass. Compiled local WASM is 223,159
bytes and its actual memory maximum is 64 MiB. Browser execution and delivery are
not inferred from these core results.

Validation Editor caught a test-harness assumption: native parse failures and
structured validation errors both exit 1. The comparison now distinguishes
native stdout findings from stderr parse failures, retaining all frozen bytes.
Evidence Custodian retains unknown metadata and original input rather than
calling the native ignored fields validated. Identity/Continuity roles introduce
no merges, equivalence claims or consumer interpretation. Consumer Boundary
Skeptic confirms no downstream adoption, graph database or publisher protocol.

The private core workflow checks the repo access boundary before running and
uploads qualification only within the private repository. Public source/content
disclosure is outside this pulse. Pulse 02 must implement and test the actual
worker/editor/file/recovery flows; Pulse 03 must deliver and rebuild the complete
authenticated demo artifact with source, notices and provenance before closure.
