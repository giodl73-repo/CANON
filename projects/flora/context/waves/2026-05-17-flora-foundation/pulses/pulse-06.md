# Pulse 06: Proof-depth CLI check

## Goal

Show one accepted FLORA fixture and one deterministic failure through the existing CLI validator.

## Proof set

- Accepted: `fixtures\proof-depth\accepted-flora.json`
- Failure: `fixtures\proof-depth\failure-flora.json`

## Command

```powershell
cargo run -p flora-cli -- validate fixtures\proof-depth\accepted-flora.json
cargo run -p flora-cli -- validate fixtures\proof-depth\failure-flora.json
```

## Reader path

Open this pulse, then inspect the two fixtures above.

## Operator path

Run the command block from the repo root and compare the JSON findings: accepted should return no errors; failure should return `duplicate_plant_id`.
