# Pulse 01 — original native validation in bounded WASM

Before adapter implementation, 81 original CLI stdout/stderr/exit controls were
captured twice and frozen in d942b67. They include all four fixtures, all eight
rite kinds, all six obligation categories, native required-field/duplicate/warning
branches, nested defaults, optional access/anchor, ignored metadata with huge
integers, Unicode/BOM/CRLF, native parse failures and unchecked nested/calendar/
evidence behavior. Thirty-one original tracked files are guarded with normalized
checkout hashes and separate raw Git hashes; frozen CLI bytes have their own hash.
The foundation metadata was corrected to normalize checkout line endings without
changing any original source or frozen CLI output.

Four original tests and the original accepted/rejected proof script pass.
The adapter calls complete unchanged rite-core validation directly using the
native deserializer, serde_ignored and end-of-input check. Native findings and
native parse debug strings remain exact; no numeric Value coercion or source
roundtrip is used. Eight adapter tests and 81 complete native/WASM reports pass.
Thirteen refusal responses also match, including whole-report refusal without
partial findings. Maxima/one-over tests sum all nested records across rites.
Strict formatting and Clippy pass; actual memory maximum is 64 MiB.

The first generated adapter lockfile updated six transitive native dependencies.
Those versions were restored before qualification; all eleven shared native
versions are now retained and the full gates rerun. Final local WASM is 227,476
bytes, SHA-256 30353af07cdd5cd0fa840f21d2ce6b1b9dad8113ea451b3016f51f3eb58b574f.
An initial test-helper Rust borrow error was fixed by cloning before mutation;
no test expectation or native behavior changed.

Only the core is qualified. Useful browser task, own-input byte custody,
recovery/mobile/privacy checks, complete raw source/notices, outside-Git replay
and actual authenticated private demo gates remain open before merge/snapshot.
No native finding grants religious/theological/legal/cultural authority, evidence
authentication, rubric score or downstream ownership/adoption.
