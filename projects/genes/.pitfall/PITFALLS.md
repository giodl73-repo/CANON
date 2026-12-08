# GENES Pitfalls

## GENES-PF-01: Biological Tree Becomes Universal Kinship

**Pattern:** A fixture, schema change, or consumer example treats biological descent
as the default family model and demotes adoption, fosterage, affinity, house,
clan, ritual, mentorship, patronage, or contested relationships to notes.

**Domain:** Kinship schemas, seed fixtures, consumer probes, lineage expansion, and
README examples.

**Detection difficulty:** Biological trees are familiar and compact, so the failure
looks like simplification until a consumer needs an alternate inheritance
system.

**Actor:** A game, history, ritual, household, or identity-system maintainer
using GENES fixtures as a starting point.

**Task:** Model kinship or inheritance pressure while preserving adoption,
fosterage, affinity, house, clan, ritual, mentorship, patronage, and contested
relationships as first-class forms.

**Surface:** `fixtures/seed-genes.json`, `QUALITY_RUBRIC.md`,
`docs/community-lineage-expansion.md`, README examples, and consumer probes.

**Likely mistake:** The maintainer collapses the fixture into a biological
parent-child tree because that representation is compact and familiar.

**Consequence:** Consumers lose the social, ritual, legal, and household
systems that make succession, care, legitimacy, and obligations meaningful.

**Owner:** GENES owns typed relationship and inheritance-system representation;
downstream repos own their domain-specific rules and consequences.

**Structural solution:** Keep relationship kinds first-class, require
system-scoped claims and a machine-readable kinship boundary, and use the
quality rubric before promoting a fixture.

**Evidence:** `docs/pitfall-boundaries.v1.json`, `README.md`, `QUALITY_RUBRIC.md`,
`.roles/parliament/kinship-steward.md`, and `docs/community-lineage-expansion.md`.

**Test:** `tests/test_genes_pitfall_policy.ps1` parses
`docs/pitfall-boundaries.v1.json` and checks that non-biological kinship forms
remain visible across docs and fixtures.

**Status:** MITIGATED

## GENES-PF-02: Succession Claim Becomes Adjudication

**Pattern:** A recognized, contested, excluded, superseded, or candidate claim is
read as GENES deciding legal inheritance, ritual legitimacy, narrative truth, or
game outcome.

**Domain:** Succession claims, claim statuses, consequence text, downstream
handoffs, and public-facing summaries.

**Detection difficulty:** Consequence text must be concrete enough to be useful, so
it can accidentally sound like a final ruling.

**Actor:** A downstream maintainer, public reader, reviewer, or future agent
reading a GENES succession claim.

**Task:** Use a recognized, contested, excluded, superseded, or candidate claim
as input to a story, game rule, ritual model, legal-adjacent note, or identity
handoff.

**Surface:** `fixtures/seed-genes.json`, CLI validation output,
`.roles/parliament/claim-conflict-reviewer.md`, product docs, and public-facing
summaries.

**Likely mistake:** The reader treats claim status and consequence text as
GENES deciding the rightful heir, legal inheritance, ritual legitimacy, or
narrative truth.

**Consequence:** GENES can appear to adjudicate outcomes that belong to a
consumer repo, a source review, or a domain-specific authority.

**Owner:** GENES owns claim shape, status, basis relationships, and evidence;
consumers own adjudication, game outcomes, legal interpretation, ritual
legitimacy, and narrative truth.

**Structural solution:** Keep status, basis relationships, evidence, and owning
consumer or domain-authority boundary visible wherever a claim is presented.

**Evidence:** `docs/pitfall-boundaries.v1.json`,
`.roles/parliament/claim-conflict-reviewer.md`,
`.roles/parliament/inheritance-systems-keeper.md`, `PRODUCT_PLAN.md`, and
`fixtures/seed-genes.json`.

**Test:** `tests/test_genes_pitfall_policy.ps1` parses
`docs/pitfall-boundaries.v1.json` and checks that GENES docs and roles keep
claim status separate from adjudication.

**Status:** MITIGATED

## GENES-PF-03: Consumer Fixture Becomes Adoption Contract

**Pattern:** A BANISH, LUCIA, CANON, RITE, CERES, PORTO, MAXIM, or TRACKER-oriented
fixture proves shape compatibility and then gets treated as full downstream
adoption or migration approval.

**Domain:** Consumer probes, compatibility fixtures, dependency intake, release
notes, and portfolio adoption reports.

**Detection difficulty:** Passing fixtures are strong evidence for portability, but
they do not cover every downstream workflow or owner decision.

**Actor:** A portfolio maintainer or downstream repo owner using a GENES fixture
to explore compatibility.

**Task:** Decide whether a GENES fixture can move into a consumer repo,
dependency intake, release note, or migration plan.

**Surface:** Consumer probes, `README.md`, `PRODUCT_PLAN.md`,
`.roles/parliament/consumer-boundary-skeptic.md`, and portfolio adoption
reports.

**Likely mistake:** The owner treats shape compatibility or a passing fixture as
full downstream adoption, migration approval, or a stable dependency contract.

**Consequence:** Downstream repos can inherit GENES semantics without their own
acceptance matrix, owner review, impact preview, or release gate.

**Owner:** GENES owns product-neutral fixture shape and validation; each
consumer owns adoption, compatibility proof, migration approval, and release
communication.

**Structural solution:** Separate probe validation from consumer-owned
acceptance matrices, import records, change-impact previews, owner review, and
release notes with a machine-readable fixture boundary.

**Evidence:** `docs/pitfall-boundaries.v1.json`, `README.md`, `PRODUCT_PLAN.md`,
`.roles/parliament/consumer-boundary-skeptic.md`, and
`docs/community-lineage-expansion.md`.

**Test:** `tests/test_genes_pitfall_policy.ps1` parses
`docs/pitfall-boundaries.v1.json` and checks that downstream boundary language
stays visible in docs and role guidance.

**Status:** MITIGATED

## GENES-PF-04: Publisher Registry Looks Like Kinship Authority

**Pattern:** A FLETCH registry row, future PEBBLE pack, CROP slice, or PROOF report
is mistaken for source certification, real-world genealogy, customer readiness,
or downstream approval.

**Domain:** Publishing, generated artifacts, source custody, and user-mode
configuration.

**Detection difficulty:** Registered assets look official and reusable even when
their source posture is repo-owned, synthetic, provisional, or planning-only.

**Actor:** A publisher-loop maintainer, portfolio reviewer, or downstream repo
consuming a GENES registry row or future generated artifact.

**Task:** Decide whether a fixture, quality rubric, capability map, PEBBLE pack,
CROP slice, or PROOF report is authoritative or ready for adoption.

**Surface:** `.fletch/registries/genes-foundation-assets.json`, future PEBBLE
or CROP artifacts, PROOF reports, and portfolio dependency reports.

**Likely mistake:** The reviewer reads a registry row as source certification,
real-world genealogy, downstream approval, or customer readiness.

**Consequence:** A repo-owned synthetic/planning artifact can be promoted as if
it were authoritative kinship evidence or a finished consumer contract.

**Owner:** GENES owns owner/custody/fetch labels for its artifacts; publisher
systems own transport; downstream repos own readiness and adoption gates.

**Structural solution:** Published artifacts must repeat owner repo, asset kind,
fetch policy, custody status, validation state, kinship authority boundary, and
downstream adoption boundary.

**Evidence:** `.fletch/registries/genes-foundation-assets.json`,
`context/waves/2026-05-17-genes-foundation/pulses/pulse-04.md`, and
`.roles/stakeholders/evidence-custodian.md`.

**Test:** `tests/test_genes_pitfall_policy.ps1` checks that GENES registry rows
preserve owner repo, fetch policy, custody status, validation state, kinship
authority boundary, and downstream adoption boundary.

**Status:** MITIGATED

## GENES-PF-05: Shared Graph Extraction Starts Before Repeated Need

**Pattern:** GENES kinship or succession graph primitives are extracted into RLINE,
SLICE, or another shared kernel before multiple consumers prove the same
product-neutral query and artifact contract.

**Domain:** Shared dependency adoption, graph/query primitives, runtime extraction,
and cross-repo architecture.

**Detection difficulty:** Kinship graphs are naturally reusable, so early extraction
can look like architectural cleanup rather than premature coupling.

**Structural solution:** Keep graph algorithms, GEDCOM/import-export, runtime
simulation, and shared query kernels deferred until repeated consumer fixtures
and owner-reviewed migration evidence exist.

**Evidence:** `README.md`, `PRODUCT_PLAN.md`, `context/waves/PHASES.md`, and
`docs/community-lineage-expansion.md`.

**Status:** MITIGATED
