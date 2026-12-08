# Pulse 01 — original validator and bounded WASM adapter

Baseline formatting, four original tests and Windows accepted/rejected proof
script pass. Before adding the adapter, 64 original CLI controls were captured
twice and committed in 105010c; 34 original source/fixture/pin/grant/doctrine
entries remain guarded. The baseline's PITFALL delta is preserved rather than
replaced; no original validator, CLI, test, fixture, native pin or grant changes.

The standalone adapter calls the complete original fauna_core::validate_document.
It preserves exact findings and native parse-error debug strings. serde_ignored
adds separate ignored paths without JSON-Value numeric coercion or reconstructing
input. Eight tests pass, including warning-only findings, large ignored integers,
separate transport/native parse errors, UTF-8 identifier limits, exact admitted
nested maxima, one-over/combined-species counts, ignored field/path budgets and
complete-report refusal with no partial findings.

The 64 complete native/WASM responses and all original CLI stdout/stderr/exit
controls match. Twelve actual-WASM resource refusal responses match native.
Shared dependency versions are retained; the original root manifests/lock are
untouched. Local WASM is 223,179 bytes, SHA-256
aa6a8e43c49309954bbc7b6abace6c27b1b9618075cf152ea4c1b8881bbfc0a4,
with an actual 64 MiB memory maximum. No ecology simulation, rubric/coverage
promotion, consumer fit/adoption or source verification is added.

Private core CI pins the reviewed head, preserves native/adapter checks and
qualifies the actual module. It checks both event-time and live upload-time
repository privacy. This is a core checkpoint: editor/file/download/recovery,
full source/notices packaging, outside-Git replay and actual authenticated final
demo gates remain open. No merge or TRACKER pointer/exception admission yet.
