# GENES

Family trees, kinship systems, lineage, and inheritance knowledge for portfolio
systems.

GENES is a Knowledge Systems repo. It does not assume one universal biological
family-tree model. It records multiple inheritance and kinship systems side by
side: biological parentage, adoption, fosterage, marriage/affinity, clan and
house membership, legal wards, ritual kinship, mentorship lines, patronage, and
contested parentage.

## Product thesis

Family and inheritance pressure shows up across history, stories, games, and
world models, but it becomes brittle if every consumer invents its own tree
rules. GENES provides product-neutral records for subjects, relationships,
inheritance systems, succession claims, and evidence so downstream repos can ask:
who is connected to whom, under which system, with what consequences, and with
what uncertainty?

## First consumers

| Consumer | Use |
|---|---|
| LUCIA | People-history, household continuity, dynasty/lineage claims, and contested descent. |
| CANON | Stable ids for people, houses, clans, inheritance claims, and continuity events. |
| RITE | Ritual kinship, adoption rites, legitimacy, mourning duties, and succession ceremonies. |
| BANISH | Settlement households, heirs, guardians, fosterage, house obligations, and scenario stakes. |
| CERES | Household labor, apprenticeship, workshop succession, estate transfer, and inheritance obligations. |
| PORTO | Household/house/place continuity where kinship affects residence, land, and route obligations. |

## Initial scope

1. Define product-neutral Rust primitives for subjects, relationships,
   inheritance systems, succession claims, evidence references, and validation
   findings.
2. Support different inheritance systems without ranking them globally.
3. Provide a CLI that validates GENES fixture records.
4. Establish the first wave/pulse process and research skill.
5. Document boundaries with LUCIA, CANON, RITE, BANISH, CERES, PORTO, MAXIM,
   CROP, PEBBLE, FLETCH, PROOF, RLINE, SLICE, and ROLES.
6. Defer graph algorithms, GEDCOM import/export, and runtime simulation until
   repeated consumers prove stable requirements.

## Non-goals

- GENES does not decide real-world legal inheritance or genealogical truth.
- GENES does not replace LUCIA narrative interpretation or CANON identity
  governance.
- GENES does not own RITE legitimacy rules, BANISH mechanics, CERES economics, or
  PORTO geography.
- GENES does not become a general graph database in the foundation wave.
- GENES does not force downstream repos to link Rust crates before artifact
  contracts are stable.

## Crates

| Crate | Role |
|---|---|
| `genes-core` | Subject, kinship relationship, inheritance system, succession claim, evidence, and validation primitives. |
| `genes-cli` | Validation CLI for GENES fixture records. |

## Rust-powered browser workbench

The private [kinship and succession workbench](browser/kinship-workbench/BUILD.md)
runs the unchanged `genes-core` validator compiled to WebAssembly. Open/edit your
subjects, relationships, inheritance systems and succession claims; inspect every
native error/warning and ignored metadata path; export independent original/
current source and exact findings/reports. Parsed systems and claims are displayed
in input order, preserving competing and excluded/superseded claims without
ranking precedence or selecting a winner. Recognized status remains supplied,
not legal inheritance, ritual legitimacy or genealogical truth.

With GENES repository access, open the
[private qualification workflow](https://github.com/giodl73-repo/GENES/actions/workflows/kinship-workbench.yml)
and download `kinship-workbench-private-demo` from a successful fully qualified
run for your chosen source commit. Extract it, serve its parent folder only on
`127.0.0.1`, and open `/GENES/`. The [build/delivery guide](browser/kinship-workbench/BUILD.md)
contains exact commands, the native CLI fallback and byte verification. Source
ZIP, compiled WASM, provenance and original licence/notices remain accessible
independently of engine startup. Rebuild expired artifacts with private workflow
dispatch and qualify the replacement before use.

Source/content/artifacts stay private. No public Pages, source subset, visibility
change, universal biological tree, consumer adoption or domain adjudication is
authorized. See [source/access scope](browser/kinship-workbench/SOURCE-SCOPE.md)
and the [wave record](context/waves/2026-11-02-private-kinship-workbench/).

## First validation

GENES uses [`QUALITY_RUBRIC.md`](QUALITY_RUBRIC.md) to score inheritance-system
clarity, relationship evidence, boundary discipline, uncertainty, and downstream
readiness before an artifact is promoted beyond a draft seed.
The 50-candidate community and lineage expansion, including the game-needs
rubric, lives in
[`docs\community-lineage-expansion.md`](docs\community-lineage-expansion.md).

```powershell
cargo fmt --check
cargo test --quiet
cargo run -p genes-cli -- validate fixtures\seed-genes.json
git grep -n "game-needs\\|community-lineage" -- README.md QUALITY_RUBRIC.md docs\community-lineage-expansion.md
```

## Proof walkthrough

Accepted result:

```powershell
cargo run -p genes-cli -- validate fixtures\seed-genes.json
```

Expected: exits 0 and prints an empty JSON array (`[]`).

Structured failure:

```powershell
cargo run -p genes-cli -- validate fixtures\bad-genes.json
```

Expected: exits 1 and prints JSON findings with codes such as `unknown_subject_ref` and `unknown_claim_system`.

## License

GENES uses separate licenses for software and content. Source code,
executable scripts, tests, configuration, and ordinary software
documentation are MIT-licensed (copyright Gio Della-Libera). Original
non-software content is licensed CC BY-NC 4.0 (copyright Gio Della-Libera);
commercial use of that content requires separate written permission.
Third-party material remains under its own terms.
See [LICENSE](./LICENSE) for the complete notice.
