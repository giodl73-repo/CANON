# CANON Capability Expansion

Source: `canon-expansion` agent run.  
Status: proposal set for rubric-driven expansion.

CANON should expand through validated identity, alias, continuity, consumer-probe,
artifact, and governance capabilities while avoiding downstream policy,
interpretation, map, economy, or game-rule ownership.

## Capability candidates

| Capability id | Title | Pressure |
|---|---|---|
| `canon-capability:namespace-registry` | Namespace registry | avoid cross-consumer ID collisions |
| `canon-capability:entity-kind-contracts` | Entity kind contracts | clarify allowed shape per kind |
| `canon-capability:alias-scope-ladder` | Alias scope ladder | distinguish exact, historical, translation, nickname, related |
| `canon-capability:alias-dispute-records` | Alias disputes | track contested equivalence |
| `canon-capability:canonical-label-policy` | Canonical label policy | stabilize display names |
| `canon-capability:external-id-crosswalks` | External ID crosswalks | map external IDs to canon IDs |
| `canon-capability:identity-merge-events` | Identity merge events | record why IDs became one |
| `canon-capability:identity-split-events` | Identity split events | record false conflation corrections |
| `canon-capability:identity-deprecation` | Identity deprecation | keep obsolete IDs traceable |
| `canon-capability:confidence-levels` | Confidence levels | mark evidence strength |
| `canon-capability:source-anchor-normalization` | Source anchor normalization | comparable path/anchor references |
| `canon-capability:identity-minimum-record` | Minimum identity record | required fields for stable entity use |
| `canon-capability:event-kind-registry` | Event kind registry | standardize decision/adoption/backfill/publication events |
| `canon-capability:event-participant-roles` | Participant roles | subject, source, adopter, affected entity |
| `canon-capability:timeline-label-rules` | Timeline label rules | validate dates, eras, fuzzy labels |
| `canon-capability:continuity-consequence-types` | Consequence types | comparable event outcomes |
| `canon-capability:decision-lineage` | Decision lineage | repo/product decision trace |
| `canon-capability:adoption-events` | Adoption events | consumer adoption of canon bundles |
| `canon-capability:source-backfill-events` | Source backfill events | evidence added after identity creation |
| `canon-capability:schema-change-events` | Schema change events | canon schema migration history |
| `canon-capability:publication-events` | Publication events | generated pack/report releases |
| `canon-capability:scenario-iteration-events` | Scenario iteration events | BANISH scenario identity across prototypes |
| `canon-capability:historical-era-events` | Historical era events | era/person/work continuity |
| `canon-capability:dependency-change-events` | Dependency change events | repo dependency adoption/deferral |
| `canon-capability:lucia-person-probe` | LUCIA person probe | stable people/figures |
| `canon-capability:lucia-era-probe` | LUCIA era probe | eras and period aliases |
| `canon-capability:lucia-work-probe` | LUCIA work probe | texts and artifacts |
| `canon-capability:maxim-concept-probe` | MAXIM concept probe | guide/source-pack concept aliases |
| `canon-capability:maxim-topic-map-probe` | MAXIM topic map probe | concept neighborhoods |
| `canon-capability:porto-place-probe` | PORTO place probe | place/region IDs |
| `canon-capability:porto-route-probe` | PORTO route probe | route identity across slices |
| `canon-capability:ceres-facility-probe` | CERES facility probe | facilities across reports |
| `canon-capability:ceres-material-probe` | CERES material probe | material aliases |
| `canon-capability:tracker-repo-probe` | TRACKER repo probe | repo lineage |
| `canon-capability:tracker-pulse-probe` | TRACKER pulse probe | waves, pulses, events |
| `canon-capability:banish-gamepack-probe` | BANISH gamepack probe | scenario continuity |
| `canon-capability:canon-bundle-manifest` | Bundle manifest | entities/events included in a pack |
| `canon-capability:portable-canon-pack` | Portable canon pack | transfer artifact shape |
| `canon-capability:fetchable-registry-index` | Registry index | published canon packs |
| `canon-capability:proof-report-contract` | PROOF report contract | validation/status report inputs |
| `canon-capability:crop-neighborhood-contract` | CROP neighborhood contract | identity/event subgraph cuts |
| `canon-capability:artifact-versioning` | Artifact versioning | schema/content versions |
| `canon-capability:artifact-digest-fields` | Artifact digest fields | tamper/change detection |
| `canon-capability:consumer-compatibility-matrix` | Compatibility matrix | accepted bundle versions by consumer |
| `canon-capability:validation-finding-taxonomy` | Finding taxonomy | standardized errors/warnings/info |
| `canon-capability:fixture-generation-contract` | Fixture generation contract | generated test/probe fixture shape |
| `canon-capability:release-note-events` | Release note events | canon-impacting release changes |
| `canon-capability:downstream-import-records` | Import records | downstream artifact imports |
| `canon-capability:review-panel-roles` | Review panel roles | ROLES-based identity/source review |
| `canon-capability:source-custody-records` | Source custody records | evidence source ownership |
| `canon-capability:boundary-statements` | Boundary statements | product ownership notes |
| `canon-capability:consumer-non-goal-checks` | Consumer non-goal checks | avoid absorbing product logic |
| `canon-capability:review-status-fields` | Review status fields | draft/reviewed/adopted/deprecated |
| `canon-capability:orphan-entity-detection` | Orphan entity detection | entities unused by events/bundles |
| `canon-capability:unresolved-alias-detection` | Unresolved alias detection | aliases lacking evidence/scope |
| `canon-capability:evidence-coverage-score` | Evidence coverage score | supported entities/events |
| `canon-capability:consumer-fixture-coverage` | Consumer fixture coverage | probe coverage by consumer |
| `canon-capability:collision-detection` | Collision detection | duplicate labels/IDs across namespaces |
| `canon-capability:change-impact-preview` | Change impact preview | consumers affected by canon edits |
| `canon-capability:rline-extraction-evidence` | RLINE extraction evidence | repeated primitive demand before extraction |

## Repeated rubric gaps

1. Namespace safety: IDs avoid cross-consumer collisions and preserve ownership.
2. Evidence addressability: every claim has stable `source_id`, path, and optional
   anchor.
3. Boundary discipline: records name what CANON does not own.
4. Continuity auditability: merges, splits, deprecations, adoptions, and schema
   changes need events.
5. Consumer probe coverage: major consumers have representative validating
   fixtures.
6. Artifact portability: bundles need manifest, version, compatibility, and digest
   metadata.
7. Review lifecycle clarity: records expose draft/reviewed/adopted/deprecated
   state.
