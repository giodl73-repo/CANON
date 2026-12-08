# STORM Invariants

## STORM-I-01: Weather System IDs Are Unique

**Status:** ENFORCED

**Invariant:** A STORM document cannot contain the same `system_id` more than
once without producing a validation error.

**Why it matters:** Hazard events, preparedness profiles, recovery windows, and
downstream handoffs depend on stable weather-system references.

**Evidence:** `crates/storm-core/src/lib.rs`.

**Enforcement:** `validate_document` emits `duplicate_system_id` when the same
weather system id appears more than once.

## STORM-I-02: Hazard Events Reference Declared Weather Systems

**Status:** VERIFIED

**Invariant:** Every hazard event must reference a declared weather system in
the same STORM document.

**Why it matters:** A hazard without a known weather source can become a loose
damage event or downstream mechanic rather than evidence-backed weather
pressure.

**Evidence:** `crates/storm-core/src/lib.rs` and
`fixtures/fail-unknown-weather-system.json`.

**Test:** `cargo test hazard_events_must_reference_weather_systems` and
`cargo run -p storm-cli -- validate fixtures\fail-unknown-weather-system.json`.

## STORM-I-03: Preparedness And Recovery Reference Declared Hazards

**Status:** VERIFIED

**Invariant:** Preparedness profiles and recovery windows must reference
declared hazard events.

**Why it matters:** Preparation and recovery claims without a hazard target can
turn into general advice or consumer-owned scheduling policy.

**Evidence:** `crates/storm-core/src/lib.rs` and `fixtures/seed-storm.json`.

**Test:** `cargo test recovery_windows_must_reference_hazards`.

## STORM-I-04: Signals, Exposure, Consequence, And Handoffs Stay Visible

**Status:** ENFORCED

**Invariant:** Weather systems need seasonality and signal records; hazard
events need exposure, consequence, and affected-system handoff records.

**Why it matters:** Weather pressure is only useful downstream when timing,
exposure, and ownership are explicit.

**Evidence:** `crates/storm-core/src/lib.rs`, `QUALITY_RUBRIC.md`, and
`fixtures/seed-storm.json`.

**Enforcement:** `validate_document` requires seasonality, exposure,
consequence, and handoff text, and warns on missing weather signals or handoffs.

## STORM-I-05: Foundation Fixture Proves Bounded Handoffs

**Status:** VERIFIED

**Invariant:** The foundation seed keeps weather, hazard, preparedness, recovery,
and downstream handoffs distinct in one validated document.

**Why it matters:** STORM exists to create reusable hazard pressure without
becoming a map, economy, ecology, ritual, identity, narrative, or game engine.

**Evidence:** `fixtures/seed-storm.json`, `README.md`, and `QUALITY_RUBRIC.md`.

**Test:** `cargo run -p storm-cli -- validate fixtures\seed-storm.json`.

## STORM-I-06: Claim Boundaries Are Machine-Readable

**Status:** VERIFIED

**Invariant:** Weather pressure, hazard handoffs, preparedness profiles, and
recovery windows expose what they can support and which emergency-advice,
consumer-model, or universal-playbook claims they cannot support.

**Why it matters:** Concrete weather and preparedness language is useful because
it sounds actionable; that same usefulness can accidentally imply safety
authority, downstream damage-model ownership, or generic preparedness advice.

**Evidence:** `docs/storm-claim-boundaries.v1.json` and
`crates/storm-core/tests/pitfall_policy.rs`.

**Test:** `cargo test -p storm-core --test pitfall_policy`.
