# Wave: GENES Foundation

## Goal

Create GENES as the Knowledge Systems repo for kinship, family trees, lineage,
inheritance systems, succession claims, and household continuity.

## Thesis

The portfolio needs family-tree capability without assuming one universal
inheritance model. GENES should preserve biological, adoptive, affinal, house,
clan, legal, ritual, mentorship, patronage, and contested relationships as
validated records that downstream repos can interpret through their own product
boundaries.

## Pulse table

| Pulse | Title | Status | Outcome |
|------:|-------|--------|---------|
| 01 | Workspace foundation | active | Create repo skeleton, Rust crates, seed fixture, docs, skills, and first tested contract. |
| 02 | Consumer probes | pending | Add BANISH/LUCIA/CANON/RITE fixture probes and panel-loop review. |
| 03 | Source custody | pending | Define research/source expectations before broad genealogy adoption. |
| 04 | Publisher planning | active | First FLETCH local registry seed published; CROP/PEBBLE/PROOF boundaries remain planned. |

## Success criteria

- README explains GENES and first validation commands.
- Product plan names multiple inheritance systems and non-goals.
- Rust core and CLI validate the seed fixture.
- Wave/pulse scaffolding and repo-local skills exist.
- TRACKER dependency intake records chain placement.

## Validation

```powershell
cargo fmt --check
cargo test
cargo run -p genes-cli -- validate fixtures\seed-genes.json
git grep -n "GENES" -- README.md PRODUCT_PLAN.md context\waves\PHASES.md
```
