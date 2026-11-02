# Pulse 02 — local editor, worker and byte custody

The private preview opens/edits a supplied CANON ledger and calls the original
validator in a worker. Every native finding remains visible with its exact
severity/code/location/message. Navigation deliberately selects the first
matching source label rather than inventing a unique native line identity.
Warnings do not become errors, ignored metadata is separately disclosed, and
no native success is called identity, source, historical or consumer approval.

Opened originals remain exact Blob bytes. Until editing, the current source
string also retains CRLF/BOM bytes through strict UTF-8 decoding; no typed-schema
roundtrip replaces unknown fields or large ignored integers. Edit, restore and
one-step undo retain a separate original. Invalid UTF-8/oversize files retain the
previous editor buffer and provide a rejected-file download instead of losing
bytes. Finding and complete-report downloads retain exact Rust strings.

Read/example generation tokens and worker job/generation fences discard older
results and failures. Startup is bounded to fifteen seconds, compute to ten,
and file/example reads to eight. Cancellation/restart retains inputs. The real
worker is tested through all 35 complete native report cases and seven complete
admission cases. Supplied evidence paths are never resolved or uploaded.

Twenty-six browser cases pass locally under `/CANON/`, including normal and
warning/error/metadata flows, native source navigation, exact exports, CRLF/BOM,
malformed/empty/invalid UTF-8/oversize input, original/current separation,
deadlines, cancellation, stale reads/examples/failures, inert supplied text,
non-upload, keyboard and 390px layout. Desktop/mobile screenshots were visually
reviewed; original validation algorithms, schemas, CLI, pins and tests remain
guarded. The local WASM remains 223,159 bytes with the original 64 MiB maximum.

Core hosted run `41530847101` passed at `bc7c7c5`. The updated private workflow
adds preview construction and the browser suite, retaining the private-repo guard
and no Pages/public-upload path. Preview qualification is distinct from final
authenticated artifact delivery. Pulse 03 still owns exact committed source,
original dependency/runtime notices, source-ZIP rebuild and actual private
artifact download/byte checks before merge or TRACKER pointer admission.

One earlier full run stalled fetching the recovery example before the five-second
assertion deadline (25/26). No native comparison failed. The affected recovery
case then passed five consecutive times, followed by a complete 26/26 run; no
assertion or application deadline was relaxed. Fetch-timeout retention remains
separately exercised with a controlled stalled response.
