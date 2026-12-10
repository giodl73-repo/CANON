# CANON

The same institution can turn up under several names, and one name can refer
to more than one entity. CANON gives a record a stable identity and a way to
show what evidence connects an alias, event, or continuity claim to it.

<a href="https://giodl73-repo.github.io/CANON/canon/"><img src="docs/images/unknown-participant.png" alt="CANON identity workbench findings for a synthetic ledger whose event references an unknown participant" width="700"></a>

*In the identity workbench, load **Unknown participant** and choose **Check
current JSON**. The native finding points back to the event that refers to a
missing entity.*

## Try an identity check

[Open the identity workbench](https://giodl73-repo.github.io/CANON/canon/) and
compare the **Synthetic ledger** with **Unknown participant**. A valid
reference can lead a reader from the event back to its entity record.
An unresolved reference shows which connection needs evidence or correction.
For a source-backed example, [follow a FONTES claim to an institution](#trace-a-fontes-claim-to-an-institution).

The [project catalog](projects/README.md) includes animal and plant records,
kinship and succession, places and travel, ritual calendars, and weather
scenarios. CANON owns the identity and continuity model. Each project owns
its domain records, fixtures, and validation.

[Project integration](PROJECT_INTEGRATION.md) · [Review roles](.roles/ROLE.md) · [License and source rights](LICENSE)

## Product thesis

The portfolio now has several knowledge systems that need stable identity:

- LUCIA needs people, eras, cultural figures, and historical continuity.
- MAXIM needs canonical concepts across guides and source packs.
- CERES needs facilities, industries, materials, and economic actors to keep the
  same identity across catalogs and reports.
- PORTO needs places, routes, regions, and facility references to stay aligned
  across maps and downstream game slices.
- TRACKER needs durable project decisions, repo lineage, and pulse history.

CANON gives these systems a shared way to say: this entity, event, or continuity
claim is the same thing as that one, here are its aliases, here is the evidence,
and here is the boundary between canonical identity and product-specific policy.

## First consumers

| Consumer | Use |
|---|---|
| LUCIA | Map people, eras, figures, events, and established-story references without replacing chapter prose. |
| PORTO | Canonicalize place, route, region, and facility-reference identifiers. |
| CERES | Normalize facilities, industries, materials, and catalog identity across reports. |
| MAXIM | Resolve concepts and aliases across guides, source packs, and topic maps. |
| TRACKER | Record durable repo, pulse, decision, and dependency-chain continuity. |
| BANISH | Preserve stable scenario, place, facility, and design-concept ids across playable iterations. |

## Trace a FONTES claim to an institution

Open the [MIT course fixture](fixtures/consumers/fontes-mit-course.json).
Follow the Spring 2013 event's participant to the institution record, then
follow the alias evidence to the pinned FONTES registry and search for
`fontes.anth.mit-21a-00.course`. FONTES records the source URL and reuse
conditions. CANON supplies the stable institution ID.

From this checkout, validate the fixture:

    cargo run --locked -p canon-cli -- validate fixtures/consumers/fontes-mit-course.json

Expect `[]` and exit code zero. Validation checks the record and its local
references. Readers can follow the source pointer to review the claim.

## BANISH gamepack probes

CANON validates BANISH's ten-game knowledge-system pack through
`fixtures\consumers\banish-ten-gamepack.json` and the Design Labs-derived
panel-loop pack through
`fixtures\consumers\banish-panel-loop-gamepack.json`. These fixtures are
continuity gates: each game seed must have a stable `scenario:banish:*` id,
evidence reference, and participation in a gamepack adoption event before BANISH
treats it as comparable across prototypes.

## Initial scope

1. Define product-neutral Rust primitives for canonical entities, aliases,
   evidence references, continuity events, and validation findings.
2. Provide a CLI that validates canonical records and continuity records.
3. Establish the first wave/pulse process and research skill.
4. Document boundaries with LUCIA, PORTO, CERES, MAXIM, TRACKER, CROP, PEBBLE,
   FLETCH, PROOF, and RLINE.
5. Defer extraction into shared RLINE history/context kernels until at least two
   consumers prove the same primitive needs.

## Agent expansion

The first agent-driven capability expansion run is recorded in
[`docs\capability-expansion.md`](docs\capability-expansion.md). It proposes 60
identity, continuity, consumer-probe, artifact, and governance capabilities plus
rubric-gap candidates.

## Non-goals

- CANON does not write LUCIA chapters or decide historical interpretation.
- CANON does not replace PORTO geography, CERES economics, or MAXIM content.
- CANON does not become a general graph database in the foundation wave.
- CANON does not own fetch/cache, context cropping, document rendering, or
  portable pack distribution; those remain FLETCH, CROP, PROOF, and PEBBLE.
- CANON does not force downstream repos to link Rust crates before artifact
  contracts are stable.

## Crates

| Crate | Role |
|---|---|
| `canon-core` | Canonical entity, alias, evidence, continuity event, and validation primitives. |
| `canon-cli` | Validation CLI for canonical entity and continuity fixture records. |

## Rust-powered browser workbench

The private [identity and continuity workbench](browser/identity-workbench/BUILD.md)
runs the same `canon-core` Rust validator compiled to WebAssembly. Open/edit your
CANON JSON ledger, inspect every native error/warning and ignored metadata, and
download exact findings plus independent original/current source. References
remain inert; a clean structural report does not establish identity equivalence,
historical truth, evidence authenticity, consumer adoption or publishing approval.

With CANON repository access, open the
[private qualification workflow](https://github.com/giodl73-repo/CANON/actions/workflows/identity-workbench.yml)
and download `identity-workbench-private-demo` from a successful run for your
chosen source commit. Extract the artifact, serve its parent folder only on
`127.0.0.1`, and open `/CANON/`. The [build/delivery guide](browser/identity-workbench/BUILD.md)
contains exact commands, original native CLI routes and artifact verification.
The UI provides source ZIP, compiled WASM, provenance and original notices even
when the engine cannot start. Expired artifacts can be rebuilt with the private
workflow dispatch; qualify the new run before relying on it.

All source/content remains private; no public Pages or visibility change is
part of this delivery. See [source/access scope](browser/identity-workbench/SOURCE-SCOPE.md)
and the [wave evidence](context/waves/2026-11-02-private-wasm-workbench/).

## First validation

```powershell
cargo fmt --check
cargo test
cargo run -p canon-cli -- validate fixtures\seed-canon.json
cargo run -p canon-cli -- validate fixtures\fail-unknown-participant.json
git grep -n "CANON" -- README.md PRODUCT_PLAN.md context\waves\PHASES.md
```

The seed fixture exits 0 with no findings. The failure fixture exits 1 with an
`unknown_event_participant` finding for `dangling-event`.

## License

CANON uses separate licenses for software and content. Source code,
executable scripts, tests, configuration, and ordinary software
documentation are MIT-licensed (copyright Gio Della-Libera). Original
non-software content is licensed CC BY-NC 4.0 (copyright Gio Della-Libera);
commercial use of that content requires separate written permission.
Third-party material remains under its own terms.
See [LICENSE](./LICENSE) for the complete notice.
