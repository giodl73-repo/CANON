# Source Custody Schema

PORTO can start with hand-authored seed data, but every claim must carry custody
status so downstream repos do not mistake placeholders for sourced geography.

## Required fields

| Field | Type | Required | Notes |
|---|---|---:|---|
| `source_status` | enum | yes | `provisional`, `partial`, `sourced`, `derived`. |
| `custody_note` | string | yes | Explains why this status applies. |
| `source_refs` | list | no | Required once status is `partial`, `sourced`, or `derived`. |
| `last_reviewed` | date | no | Required before downstream adoption. |

## Status meanings

| Status | Meaning | Downstream use |
|---|---|---|
| `provisional` | Hand-authored or intentionally approximate foundation data. | OK for schema tests; not OK as authoritative evidence. |
| `partial` | Some sources attached, but coverage or precision is incomplete. | OK for exploratory packets with caveats. |
| `sourced` | Sources attached and reviewed for the claim being made. | OK for downstream evidence packets. |
| `derived` | Computed from sourced or partial inputs. | OK if derivation and inputs are recorded. |

## Foundation rule

The first seed region may use `provisional` data, but every provisional place,
route, terrain, climate, or access claim must include a custody note.

## Publisher path

Later source-backfill pulses should publish:

1. PROOF-checked Markdown evidence docs.
2. CROP views for regions, places, routes, and access profiles.
3. PEBBLE packs for portable downstream context.
4. FLETCH registries for fetchable region packs.

