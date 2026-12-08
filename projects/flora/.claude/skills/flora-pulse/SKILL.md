# FLORA Pulse Skill

Use this skill for individual FLORA implementation pulses.

## Pulse requirements

- State the plant-life object being changed: plant, habitat, growth, succession,
  use/threat, or evidence.
- Add or update a fixture when schema behavior changes.
- Run:

```powershell
cargo fmt --check
cargo test
cargo run -p flora-cli -- validate fixtures\seed-flora.json
```
