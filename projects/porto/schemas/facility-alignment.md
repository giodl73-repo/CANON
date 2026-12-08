# Facility Alignment

PORTO must not duplicate RLINE's general facility primitives.

## Boundary

| System | Owns |
|---|---|
| RLINE | Reusable, product-neutral facility primitives through `rfacility-core`. |
| PORTO | Where facilities are, what places/routes constrain them, what access burden they face, and what evidence supports those claims. |
| CERES | Whether a facility or industry pencils out economically under market, cooperative, or civic lenses. |
| Game repos | How facilities become mechanics, quests, buildables, encounters, or player-facing affordances. |

## Required decision before facility schema

Before PORTO introduces a `facility` schema or field beyond `facility_refs`, the
schema pulse must document:

1. What RLINE currently exposes for general facilities.
2. Whether PORTO reuses, references, or defers that layer.
3. Which PORTO fields are only placement/access evidence.
4. Which fields are explicitly not PORTO-owned because they belong to RLINE,
   CERES, or downstream games.

## Foundation position

RLINE now exposes `rfacility-core` for product-neutral facility identity,
category, capability, and requirement primitives. PORTO therefore uses only
optional `facility_refs` fields and does not define a facility object in the
foundation schema. Future PORTO facility-adjacent work should reference or reuse
`rfacility-core::FacilitySpec` rather than creating a PORTO-only equivalent.

## Allowed PORTO facility-adjacent fields

- `facility_refs` - references to external or future facility records.
- `functions` on places - broad place functions such as market, milling, civic
  services, or transit.
- `ceres_bridge_notes` - explanation of how access affects a CERES industry.

## Disallowed until RLINE alignment

- PORTO-owned facility lifecycle models.
- PORTO-owned facility cost, staffing, or throughput formulas.
- PORTO-owned facility class hierarchy beyond references and place functions.

