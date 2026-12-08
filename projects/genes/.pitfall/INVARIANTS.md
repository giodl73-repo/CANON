# GENES Invariants

## GENES-I-01: Subject IDs Are Unique

**Invariant:** A GENES document cannot contain the same `subject_id` more than once
without producing a validation error.

**Why it matters:** Stable subject references are the base contract for
relationships, systems, claims, evidence, and downstream handoffs.

**Evidence:** `crates/genes-core/src/lib.rs`.

**Enforcement:** `validate_document` emits `duplicate_subject_id` when the same
subject id appears more than once.

**Status:** ENFORCED

## GENES-I-02: Relationships Reference Declared Subjects

**Invariant:** Every kinship relationship must reference declared `from_subject` and
`to_subject` records in the same GENES document.

**Why it matters:** Dangling kinship edges create false lineage and cannot be safely
consumed by LUCIA, CANON, RITE, CERES, PORTO, or BANISH.

**Evidence:** `crates/genes-core/src/lib.rs` and `fixtures/bad-genes.json`.

**Test:** `cargo test relationships_must_reference_declared_subjects`.

**Status:** VERIFIED

## GENES-I-03: Claims Reference Declared Systems And Basis Relationships

**Invariant:** Every succession claim must reference a declared inheritance system,
and every basis relationship must reference a declared relationship.

**Why it matters:** A claim without an inspectable system or basis can become a
hidden adjudication rather than a reviewable record.

**Evidence:** `crates/genes-core/src/lib.rs`, `fixtures/seed-genes.json`, and
`fixtures/bad-genes.json`.

**Test:** `cargo test claims_must_reference_declared_systems` and
`cargo run -p genes-cli -- validate fixtures\bad-genes.json`.

**Status:** VERIFIED

## GENES-I-04: Evidence Gaps Stay Visible

**Invariant:** Subjects, relationships, and succession claims without evidence
references produce warnings instead of being silently accepted as fully grounded.

**Why it matters:** Kinship and inheritance records are easy to overstate when
evidence is incomplete, conflicting, synthetic, or merely illustrative.

**Evidence:** `crates/genes-core/src/lib.rs`, `QUALITY_RUBRIC.md`, and
`.roles/stakeholders/evidence-custodian.md`.

**Enforcement:** `validate_document` emits `subject_without_evidence`,
`relationship_without_evidence`, and `claim_without_evidence` warnings.

**Status:** ENFORCED

## GENES-I-05: Foundation Fixture Proves Multiple Systems

**Invariant:** The foundation seed keeps bloodline, house adoption, and ritual
kinship distinct in one validated document.

**Why it matters:** The repo exists to prevent consumers from assuming one universal
biological tree or one global inheritance rule.

**Evidence:** `fixtures/seed-genes.json`, `README.md`, and `QUALITY_RUBRIC.md`.

**Test:** `cargo run -p genes-cli -- validate fixtures\seed-genes.json`.

**Status:** VERIFIED

## GENES-I-06: Pitfall Boundaries Stay Machine-Readable

**Invariant:** Biological tree scope, succession non-adjudication, and consumer
fixture adoption limits are recorded in `docs/pitfall-boundaries.v1.json` with
GENES as relationship and claim-shape owner and downstream repos or domain
authorities as adjudication/adoption owners.

**Why it matters:** Kinship fixtures and succession claims are useful because
they name relationships and consequences, but that usefulness can make a
biological tree, recognized claim, or passing consumer fixture look like
universal kinship, adjudication, or adoption authority.

**Evidence:** `docs/pitfall-boundaries.v1.json` and
`tests/test_genes_pitfall_policy.ps1`.

**Test:** `powershell -NoProfile -ExecutionPolicy Bypass -File tests\test_genes_pitfall_policy.ps1`.

**Status:** VERIFIED
