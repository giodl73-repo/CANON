# GENES Quality Rubric

Score each promoted GENES artifact 0-4 on each axis. A fixture is ready for
downstream prototype use only when every axis is at least 3.

| Axis | 0 | 2 | 4 |
|---|---|---|---|
| Inheritance-system clarity | A generic family tree is assumed. | One inheritance rule is named. | Multiple systems can coexist with explicit precedence, scope, or non-precedence. |
| Relationship specificity | People are connected vaguely. | Relationship labels are present. | Relationship kind, direction, active system, and consequence are explicit. |
| Evidence and uncertainty | Claims are asserted without source or status. | Evidence or status is present. | Evidence, claim status, contested links, and uncertainty are machine-checkable. |
| Downstream boundary | GENES owns story, law, economy, or ritual outcomes. | Consumers are named. | GENES keeps kinship/inheritance records separate from LUCIA interpretation, CANON identity, RITE legitimacy, CERES economics, PORTO geography, and BANISH rules. |
| Consumer readiness | Artifact is descriptive only. | A consumer is named. | Fixtures can be validated and handed to a downstream repo without bespoke interpretation. |

## Game-needs rubric

Use
[`docs\community-lineage-expansion.md`](docs\community-lineage-expansion.md)
for the game-needs rubric that scores household continuity, succession pressure,
claim conflict, adoption/fosterage support, ritual/legal split, playable
consequences, evidence/certainty, and cross-system handoff.

Repeated scoring gaps to reject before promotion:

- Treating biological descent as the only inheritance system.
- Describing a conflict in prose without claim status, basis relationships,
  consequence, and evidence.
- Letting GENES decide sibling repo concerns such as BANISH mechanics, LUCIA
  interpretation, CANON identity governance, RITE legitimacy, CERES economics,
  or PORTO geography.

## Foundation gate

A GENES seed passes the first gate when it proves at least two inheritance systems
can coexist without one hardcoded family-tree model. The initial seed uses
bloodline, house adoption, and ritual kinship to prove that recognized succession,
contested parentage, and non-property support obligations can be represented
together.

Validation:

```powershell
cargo run -p genes-cli -- validate fixtures\seed-genes.json
```
