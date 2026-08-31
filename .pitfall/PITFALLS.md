# CANON Pitfalls

## CANON-PF-01: Alias Evidence Becomes Identity Merge

**Status:** MITIGATED

**Pattern:** A related, historical, translated, nickname, or weakly evidenced
alias is treated as exact canonical identity.

**Domain:** Entity records, alias scopes, consumer probes, historical identity,
and concept crosswalks.

**Actor:** Identity maintainer, source-corpus editor, downstream consumer,
historical researcher, or future agent cleaning duplicate records.

**Task:** Add or use aliases while preserving whether the evidence supports
exact identity, relatedness, translation, nickname, dispute, split, or merge.

**Surface:** Entity fixtures, alias scopes, validation output, capability
expansion notes, consumer probes, and source-custody review.

**Likely mistake:** Treat a searchable or familiar alias as exact canonical
identity because it makes a record easier to find or deduplicate.

**Consequence:** Downstream repos can lose contested identity distinctions and
inherit an unsupported merge as if CANON had proven equivalence.

**Owner:** CANON identity steward and evidence custodian.

**Detection difficulty:** Aliases make records easier to find, so overmerging
looks like helpful deduplication until a consumer needs the distinction.

**Structural solution:** Keep alias-scope ladders, dispute records, confidence
levels, and split/merge events before strengthening equivalence claims.

**Test:** `cargo test -p canon-cli --test pitfall_policy` verifies the
machine-readable alias-scope boundary and blocked overmerge claims.

**Evidence:** `docs/pitfall-boundaries.v1.json`,
`docs/capability-expansion.md`, `.roles/parliament/identity-steward.md`, and
`.roles/stakeholders/evidence-custodian.md`.

## CANON-PF-02: Continuity Event Becomes Downstream Interpretation

**Status:** MITIGATED

**Pattern:** A CANON continuity event describes consequences so richly that it
starts deciding LUCIA meaning, GENES kinship, PORTO maps, CERES economics, RITE
legitimacy, BANISH mechanics, or TRACKER policy.

**Domain:** Continuity events, consumer probes, adoption events, and publication
records.

**Actor:** Continuity editor, consumer fixture author, publication author,
downstream repo, or portfolio maintainer.

**Task:** Record continuity consequences without deciding meaning, kinship,
map, economy, legitimacy, gameplay, or portfolio policy.

**Surface:** Continuity-event fixtures, consumer probes, adoption records,
publication records, product plan, and role reviews.

**Likely mistake:** Write consequence text so rich that descriptive continuity
quietly becomes a consumer-owned judgment or product decision.

**Consequence:** LUCIA, GENES, PORTO, CERES, RITE, BANISH, or TRACKER can
inherit policy from CANON instead of owning its interpretation lane.

**Owner:** CANON continuity keeper and consumer-boundary skeptic.

**Detection difficulty:** Consequences are necessary for continuity, but they
can quietly turn descriptive identity history into consumer-owned judgment.

**Structural solution:** Keep continuity consequences descriptive and route
interpretation, kinship, map, economy, legitimacy, game, and portfolio policy
back to the owning repo.

**Test:** `cargo test -p canon-cli --test pitfall_policy` verifies the
machine-readable continuity consequence boundary and consumer-owned lanes.

**Evidence:** `docs/pitfall-boundaries.v1.json`, `.roles/ROLE.md`,
`.roles/parliament/consumer-boundary-skeptic.md`, and `PRODUCT_PLAN.md`.

## CANON-PF-03: Consumer Probe Becomes Adoption Contract

**Status:** MITIGATED

**Pattern:** A validating consumer fixture is treated as proof that the consumer
has adopted CANON as a stable dependency or that every consumer workflow is
covered.

**Domain:** LUCIA, PORTO, CERES, MAXIM, TRACKER, BANISH, and future consumer
fixtures.

**Actor:** Consumer integrator, release reviewer, portfolio maintainer, fixture
author, or future dependency adopter.

**Task:** Validate a bounded consumer fixture without treating it as full
consumer adoption, coverage, or compatibility.

**Surface:** Consumer fixtures, README probe docs, CLI validation, product plan,
capability expansion notes, and future compatibility matrices.

**Likely mistake:** Read a passing probe as proof that a consumer has adopted
CANON as a stable dependency or that every relevant workflow is covered.

**Consequence:** Portfolio or release status can claim adoption before the
consumer owns import records, change-impact review, compatibility, and release
notes.

**Owner:** CANON validation editor, consumer-boundary skeptic, and affected
consumer repo owner.

**Detection difficulty:** Passing fixtures are concrete and useful, but they
represent bounded probes rather than a complete migration contract.

**Structural solution:** Separate probe validation from consumer compatibility
matrices, import records, change-impact previews, owner approval, and release
notes.

**Test:** `cargo test -p canon-cli --test pitfall_policy` verifies the
machine-readable consumer-probe boundary and non-contract adoption gates.

**Evidence:** `docs/pitfall-boundaries.v1.json`, `README.md`,
`PRODUCT_PLAN.md`, `fixtures/consumers`, and `docs/capability-expansion.md`.

## CANON-PF-04: Publisher Registry Looks Like Canon Authority

**Status:** MITIGATED

**Pattern:** A FLETCH registry row, future PEBBLE pack, CROP neighborhood, or
PROOF report is mistaken for identity truth, source certification, customer
readiness, or downstream approval.

**Domain:** Publishing, generated artifacts, source custody, and user-mode
configuration.

**Actor:** Publisher, registry maintainer, downstream consumer, public reader,
or future agent configuring generated artifact paths.

**Task:** Publish or consume FLETCH, PEBBLE, CROP, PROOF, or registry artifacts
without treating generated availability as identity truth, source
certification, customer readiness, or adoption approval.

**Surface:** FLETCH registry, publisher pulse, product plan, README non-goals,
capability expansion artifact list, and future generated packs/reports.

**Likely mistake:** Treat a local-file registry row, generated pack, crop view,
or proof report as proof that CANON identity claims are authoritative or
consumer-approved.

**Consequence:** Provisional identity or bounded consumer-probe artifacts can
look like source-certified canon truth, weakening custody and downstream
release gates.

**Owner:** CANON evidence custodian, validation editor, and publisher/export
owner.

**Detection difficulty:** Registered and generated artifacts look official even
when the underlying identity evidence is provisional, partial, or merely a
consumer probe.

**Structural solution:** Generated and published artifacts must repeat owner
repo, asset kind, evidence status, source truth, artifact authority, and
downstream adoption boundary.

**Evidence:** `.fletch/registries/canon-foundation-assets.json`,
`crates/canon-cli/tests/pitfall_policy.rs`,
`context/waves/2026-05-17-canon-foundation/pulses/pulse-05.md`, and
`PRODUCT_PLAN.md`.

**Test:** `cargo test -p canon-cli --test pitfall_policy`.

## CANON-PF-05: RLINE Extraction Starts Before Repeated Need

**Status:** MITIGATED

**Pattern:** CANON identity or continuity primitives are extracted into shared
RLINE history/context kernels before at least two downstream repos prove the
same product-neutral need.

**Domain:** Shared dependency adoption, history/context primitives, runtime
crate extraction, and cross-repo architecture.

**Detection difficulty:** Shared identity primitives are genuinely reusable, so
early extraction can look like architecture hygiene instead of premature
coupling.

**Structural solution:** Keep RLINE extraction deferred until repeated
consumer need, stable artifact contracts, and owner-reviewed migration evidence
exist.

**Evidence:** `README.md`, `PRODUCT_PLAN.md`, `context/waves/PHASES.md`, and
`docs/capability-expansion.md`.
