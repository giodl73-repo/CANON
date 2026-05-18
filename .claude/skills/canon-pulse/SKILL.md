# CANON Pulse

Use this skill for one focused CANON implementation pulse.

## Checklist

1. Name the consumer or schema boundary being changed.
2. Update Rust types, fixtures, and docs together.
3. Add or update validation commands in the pulse file.
4. Run `cargo fmt --check`, `cargo test`, and the relevant `canon validate`
   command.
5. Keep product-specific policy in the owning repo.
