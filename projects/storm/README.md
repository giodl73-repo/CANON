# STORM

Weather systems, seasonal hazards, disasters, preparedness, and recovery-window
knowledge for portfolio systems.

STORM is a Knowledge Systems repo. It does not own maps, economies, ecology,
ritual legitimacy, or game mechanics. It owns product-neutral records for
weather systems, hazard events, warning signals, exposure, preparedness tradeoffs,
downstream handoffs, and recovery windows.

## Private Rust/WASM task

Open or edit weather/hazard/preparedness/recovery JSON and run the unchanged
native structural validator in a browser worker. Original/current source, exact
findings and complete reports have independent downloads. The
[private workflow](https://github.com/giodl73-repo/STORM/actions/workflows/hazard-workbench.yml)
provides `hazard-workbench-private-demo` only after full successful qualification.
Follow the [build and delivery guide](browser/hazard-workbench/BUILD.md), download
while authenticated and serve on loopback. Full source, compiled WASM, split
grants and dependency/runtime notices are included. Repository/source/content/
artifacts remain private; no public Pages is published. Structural findings do
not establish forecasts, safety, preparation effectiveness, evidence authenticity,
rubric scores, registry authority or downstream adoption. Use the existing native
CLI below for larger inputs.

## Product thesis

Weather and disasters become shallow when they are only random events or damage
modifiers. STORM provides portable records that let downstream systems ask: what
weather pattern is active, what signals announce it, who or what is exposed, what
preparedness changes the outcome, when recovery is possible, and which sibling
repo owns the resulting map, economy, ecology, ritual, or game decision?

## First consumers

| Consumer | Use |
|---|---|
| PORTO | Route closures, terrain access, floodplains, coastlines, visibility, and hazard geography. |
| CERES | Crop loss, storage damage, fuel shock, labor interruption, production downtime, and recovery cost. |
| FAUNA | Animal displacement, disease-vector habitat, shelter stress, migration disruption, and livestock exposure. |
| FLORA | Drought, frost, flood, fire weather, regrowth, blight windows, windthrow, and soil recovery. |
| RITE | Public obligations, disaster rites, legitimacy of evacuation, mourning, restitution, and recovery ceremonies. |
| BANISH | Playable settlement-pressure scenarios without STORM owning game rules. |
| CANON | Stable ids for named weather systems, hazard events, and continuity consequences. |

## Initial scope

1. Define product-neutral Rust primitives for weather systems, hazard events,
   warning signals, affected downstream systems, preparedness profiles, recovery
   windows, evidence references, and validation findings.
2. Provide a CLI that validates STORM fixture records.
3. Establish the first wave/pulse process and research skill.
4. Document boundaries with PORTO, CERES, FAUNA, FLORA, RITE, BANISH, CANON,
   LUCIA, MAXIM, CROP, PEBBLE, FLETCH, PROOF, RLINE, SLICE, and ROLES.
5. Defer forecasting models, climate simulation, emergency advice, and runtime
   disaster mechanics until repeated consumers prove stable requirements.

## Non-goals

- STORM does not provide real-world emergency, weather, or climate advice.
- STORM does not replace PORTO geography, CERES economics, FAUNA/FLORA ecology,
  RITE legitimacy, LUCIA interpretation, CANON identity, or BANISH mechanics.
- STORM does not become a forecasting engine or climate model in the foundation
  wave.
- STORM does not force downstream repos to link Rust crates before artifact
  contracts are stable.

## Crates

| Crate | Role |
|---|---|
| `storm-core` | Weather, hazard, preparedness, recovery, evidence, and validation primitives. |
| `storm-cli` | Validation CLI for STORM fixture records. |

## First validation

STORM uses [`QUALITY_RUBRIC.md`](QUALITY_RUBRIC.md) to score hazard clarity,
signal/exposure evidence, preparedness tradeoffs, recovery windows, downstream
handoff, and boundary discipline before an artifact is promoted beyond a draft
seed.

Scenario expansion and game-facing fixture triage live in
[`docs\scenario-expansion.md`](docs\scenario-expansion.md) and
[`docs\game-needs-rubric.md`](docs\game-needs-rubric.md).

```powershell
cargo fmt --check
cargo test --quiet
cargo run -p storm-cli -- validate fixtures\seed-storm.json
cargo run -p storm-cli -- validate fixtures\fail-unknown-weather-system.json
git grep -n "scenario-expansion\|game-needs-rubric\|STORM-SCN-050" -- README.md QUALITY_RUBRIC.md docs\scenario-expansion.md docs\game-needs-rubric.md
```

The seed fixture exits 0 with no error findings. The failure fixture exits 1
with an `unknown_weather_system` finding for `hazard:unresolved-flood`.

## License

STORM uses separate licenses for software and content. Source code,
executable scripts, tests, configuration, and ordinary software
documentation are MIT-licensed (copyright Gio Della-Libera). Original
non-software content is licensed CC BY-NC 4.0 (copyright Gio Della-Libera);
commercial use of that content requires separate written permission.
Third-party material remains under its own terms.
See [LICENSE](./LICENSE) for the complete notice.
