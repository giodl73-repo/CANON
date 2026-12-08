# FLORA

Plant, crop, forest, orchard, soil ecology, succession, blight, fuel, medicine,
and fiber knowledge for portfolio systems.

FLORA is a Knowledge Systems repo. It does not own game mechanics, commodity
pricing, route geometry, or cultural interpretation. It owns the evidence and
validation layer that lets downstream systems reason about plant life as growth,
regeneration, depletion, succession, disease, material culture, and seasonal
constraint.

## Product thesis

World systems become brittle when plants are only yields. FLORA provides
portable records for plant taxa, growth cycles, habitat constraints,
succession stages, blights, harvest uses, fuel/fiber/medicine value, and
soil pressure so downstream repos can model plant life as a living substrate.

## First consumers

| Consumer | Use |
|---|---|
| BANISH | Add regeneration, blight, woodland, orchard, crop, medicine, and fuel pressure to survival scenarios. |
| CERES | Ground plant outputs, inputs, processing chains, and production fragility. |
| PORTO | Constrain plant zones by climate, terrain, water access, route reach, and settlement pressure. |
| LUCIA | Connect plant practices to people-history, cultivation, ritual, medicine, famine, and livelihood records. |
| CANON | Preserve stable plant, habitat, succession, and scenario ids across fixtures. |

## Initial scope

1. Define product-neutral Rust primitives for plant records, growth cycles,
   habitat constraints, succession stages, uses, threats, evidence references,
   and validation findings.
2. Provide a CLI that validates FLORA fixture records.
3. Establish the first wave/pulse process and research skill.
4. Document boundaries with BANISH, CERES, PORTO, LUCIA, CANON, PROOF, CROP,
   PEBBLE, FLETCH, RLINE, SLICE, and ROLES.
5. Defer simulation/runtime extraction until at least two consumers prove the
   same product-neutral plant-system primitives.

## Agent expansion

[`docs\agent-expansion-experiment.md`](docs\agent-expansion-experiment.md)
defines the agent-driven experiment for expanding FLORA through 50-100 candidate
plant-life capability systems while improving the rubric after each batch.
The first expansion run is recorded in
[`docs\capability-expansion.md`](docs\capability-expansion.md).

## Non-goals

- FLORA does not replace CERES economics or PORTO geography.
- FLORA does not write LUCIA cultural interpretation or BANISH scenario rules.
- FLORA does not become a full botany, farming, or forest simulator in the
  foundation wave.
- FLORA does not own fetch/cache, context cropping, rendering, or portable pack
  distribution.
- FLORA does not force downstream repos to link Rust crates before artifact
  contracts are stable.

## Crates

| Crate | Role |
|---|---|
| `flora-core` | Plant, growth, habitat, succession, use, threat, evidence, and validation primitives. |
| `flora-cli` | Validation CLI for FLORA fixture records. |

## Rust-powered browser workbench

The private [plant-record workbench](browser/plant-workbench/BUILD.md) runs the
same `flora-core` validator compiled to WebAssembly. Open/edit plant, habitat,
growth-cycle and use/threat JSON, inspect exact native findings and ignored
metadata, and export independent original/current input and complete Rust
findings/reports. References remain inert. A clean report does not establish
botanical/biological validity, habitat fit, source authenticity, a quality-rubric
score, supported capabilities, consumer outcomes or medicinal guidance.

With FLORA repository access, open the
[private qualification workflow](https://github.com/giodl73-repo/FLORA/actions/workflows/plant-workbench.yml)
and download `plant-workbench-private-demo` from a successful fully qualified
run for your selected source commit. Extract it, serve its parent folder only on
`127.0.0.1`, and open `/FLORA/`. The [build/delivery guide](browser/plant-workbench/BUILD.md)
contains exact commands, the original native CLI fallback and verification.
Complete source, compiled WASM, provenance and original licence/notices remain
accessible independently of engine startup. Expired artifacts can be rebuilt
through private workflow dispatch; qualify any replacement artifact before use.

All source/content remains private. No public Pages, source subset, visibility
change, simulator scope or consumer adoption is authorized. See
[source/access scope](browser/plant-workbench/SOURCE-SCOPE.md) and the
[wave record](context/waves/2026-11-02-private-plant-workbench/).

## First validation

FLORA uses [`QUALITY_RUBRIC.md`](QUALITY_RUBRIC.md) to score growth pressure,
habitat grounding, use/threat specificity, downstream boundaries, and evidence
readiness before an artifact is promoted beyond a draft seed.

```powershell
cargo fmt --check
cargo test
cargo run -p flora-cli -- validate fixtures\seed-flora.json
cargo run -p flora-cli -- validate fixtures\consumers\banish-nature-rite-gamepack.json
cargo run -p flora-cli -- validate fixtures\consumers\banish-panel-loop-gamepack.json
git grep -n "FLORA" -- README.md PRODUCT_PLAN.md context\waves\PHASES.md
```

## License

FLORA uses separate licenses for software and content. Source code,
executable scripts, tests, configuration, and ordinary software
documentation are MIT-licensed (copyright Gio Della-Libera). Original
non-software content is licensed CC BY-NC 4.0 (copyright Gio Della-Libera);
commercial use of that content requires separate written permission.
Third-party material remains under its own terms.
See [LICENSE](./LICENSE) for the complete notice.
