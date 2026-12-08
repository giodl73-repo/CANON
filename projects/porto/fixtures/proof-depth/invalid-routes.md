# Invalid route custody fixture

This fixture intentionally omits `custody_note`.

```yaml
route_id: proof-route-without-custody
region_id: proof-region
from_place_id: proof-a
to_place_id: proof-b
travel_mode: foot
distance_band: near
terrain_class: [plain]
seasonality: [all_season]
capacity_band: person_only
risk_tags: []
source_status: provisional
```

```yaml
route_id: proof-route-with-unverified-status
region_id: proof-region
from_place_id: proof-a
to_place_id: proof-b
travel_mode: foot
distance_band: near
terrain_class: [plain]
seasonality: [all_season]
capacity_band: person_only
risk_tags: []
source_status: sourced
custody_note: This claim has no source_refs and must not pass the provisional validator.
```

```yaml
route_id: proof-route-with-empty-block-note
region_id: proof-region
from_place_id: proof-a
to_place_id: proof-b
travel_mode: foot
distance_band: near
terrain_class: [plain]
seasonality: [all_season]
capacity_band: person_only
risk_tags: []
source_status: provisional
custody_note: |
```

```yaml
route_id: proof-route-with-multiline-custody
region_id: proof-region
from_place_id: proof-a
to_place_id: proof-b
travel_mode: foot
distance_band: near
terrain_class: [plain]
seasonality: [all_season]
capacity_band: person_only
risk_tags: []
source_status: provisional
custody_note: |
  Hand-authored proof record.
  This multiline note must count as a custody explanation.
```

```yaml
route_id: proof-route-with-quoted-whitespace-note
region_id: proof-region
from_place_id: proof-a
to_place_id: proof-b
travel_mode: foot
distance_band: near
terrain_class: [plain]
seasonality: [all_season]
capacity_band: person_only
risk_tags: []
source_status: provisional
custody_note: '   '
```
