# CANON Pitfalls

## CANON-PF-01: Alias Evidence Becomes Identity Merge

**Status:** OPEN

**Pattern:** A related, historical, translated, nickname, or weakly evidenced
alias is treated as exact canonical identity.

**Domain:** Entity records, alias scopes, consumer probes, historical identity,
and concept crosswalks.

**Detection difficulty:** Aliases make records easier to find, so overmerging
looks like helpful deduplication until a consumer needs the distinction.

**Structural solution:** Keep alias-scope ladders, dispute records, confidence
levels, and split/merge events before strengthening equivalence claims.

**Test:** `crates/canon-core/src/lib.rs` cites `CANON-PF-01` while checking
that valid documents keep exact aliases evidence-backed.

**Evidence:** `docs/capability-expansion.md`, `.roles/parliament/identity-steward.md`,
and `.roles/stakeholders/evidence-custodian.md`.

## CANON-PF-02: Continuity Event Becomes Downstream Interpretation

**Status:** OPEN

**Pattern:** A CANON continuity event describes consequences so richly that it
starts deciding LUCIA meaning, GENES kinship, PORTO maps, CERES economics, RITE
legitimacy, BANISH mechanics, or TRACKER policy.

**Domain:** Continuity events, consumer probes, adoption events, and publication
records.

**Detection difficulty:** Consequences are necessary for continuity, but they
can quietly turn descriptive identity history into consumer-owned judgment.

**Structural solution:** Keep continuity consequences descriptive and route
interpretation, kinship, map, economy, legitimacy, game, and portfolio policy
back to the owning repo.

**Test:** `crates/canon-core/src/lib.rs` cites `CANON-PF-02` while checking
valid evidence-backed continuity events and rejecting dangling event
participants.

**Evidence:** `.roles/ROLE.md`,
`.roles/parliament/consumer-boundary-skeptic.md`, and `PRODUCT_PLAN.md`.

## CANON-PF-03: Consumer Probe Becomes Adoption Contract

**Status:** OPEN

**Pattern:** A validating consumer fixture is treated as proof that the consumer
has adopted CANON as a stable dependency or that every consumer workflow is
covered.

**Domain:** LUCIA, PORTO, CERES, MAXIM, TRACKER, BANISH, and future consumer
fixtures.

**Detection difficulty:** Passing fixtures are concrete and useful, but they
represent bounded probes rather than a complete migration contract.

**Structural solution:** Separate probe validation from consumer compatibility
matrices, import records, change-impact previews, owner approval, and release
notes.

**Test:** `crates/canon-cli/src/main.rs` cites `CANON-PF-03` while validating
the accepted seed fixture as a bounded probe, not an adoption contract.

**Evidence:** `README.md`, `PRODUCT_PLAN.md`, `fixtures/consumers`, and
`docs/capability-expansion.md`.

## CANON-PF-04: Publisher Registry Looks Like Canon Authority

**Status:** OPEN

**Pattern:** A FLETCH registry row, future PEBBLE pack, CROP neighborhood, or
PROOF report is mistaken for identity truth, source certification, customer
readiness, or downstream approval.

**Domain:** Publishing, generated artifacts, source custody, and user-mode
configuration.

**Detection difficulty:** Registered and generated artifacts look official even
when the underlying identity evidence is provisional, partial, or merely a
consumer probe.

**Structural solution:** Generated and published artifacts must repeat owner
repo, asset kind, evidence status, source truth, and downstream adoption
boundary.

**Evidence:** `.fletch/registries/canon-foundation-assets.json`,
`context/waves/2026-05-17-canon-foundation/pulses/pulse-05.md`, and
`PRODUCT_PLAN.md`.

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
