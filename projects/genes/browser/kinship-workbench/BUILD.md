# Private kinship-record workbench

Status: native/WASM/browser and full source/notices/replay gates are implemented.
Admit an individual private demo only after its complete successful workflow,
outside-Git source replay and actual authenticated download/byte checks. Inspect
build.json and inventory.json; implementation is not qualification. No public
Pages, visibility change or source/content subset is authorized.

Use Rust 1.95.0, wasm32-unknown-unknown, Python 3.11+, Node.js 22+ and
wasm-bindgen-cli exactly 0.2.127. From the repo root:

```sh
cargo +1.95.0 fmt --all --check
cargo +1.95.0 test --workspace --locked
cargo +1.95.0 test --manifest-path browser/kinship-workbench/Cargo.toml --all-targets --locked
cargo +1.95.0 clippy --manifest-path browser/kinship-workbench/Cargo.toml --all-targets --locked --no-deps -- -D warnings
python browser/kinship-workbench/build-core.py --bindgen /path/to/wasm-bindgen
```

The adapter calls unchanged genes_core::validate_document within this repo;
no Rust build correctness depends on TRACKER-relative paths. Native source,
manifests/lock, fixtures, grants, roles and doctrine stay hash-guarded; all shared
native dependency versions are retained in the standalone browser lockfile. Set
CARGO_TARGET_DIR for a reusable cache. Generated bindings/controls stay in ignored
.cache/. Cargo package genes-cli explicitly declares executable genes (genes.exe
on Windows); it is not named genes-cli. No native CLI rename is introduced.

Request: {"document":"<unchanged JSON text>"}. Native stdin and WASM evaluate
receive the same text. All 94 complete responses retain original CLI stdout/
stderr/exit behavior captured twice before the adapter, including both fixtures,
all six subject kinds, twelve relationship kinds, nine inheritance kinds and
five claim statuses, every native finding branch, unknown metadata/large integers,
Unicode, native parse errors and optional u16 precedence boundaries. Exit 1 may
mean findings with errors or a native parse failure; distinguish stdout/stderr.

Declared systems and claims are parsed display records in input order, not
normalized source, source authentication, a global precedence ranking or winner
computation. Recognized/contested/superseded statuses remain caller-supplied.
Exact original/current source must remain independent. Optional precedence is
u16 data: null/0/65535 retain native semantics, overflow/negative/fractional values
retain native parse errors. No numeric value drives a loop or ranking algorithm.

Ten adapter tests cover mixed systems/competing claims and order, native u16
semantics, checked references, warning-only outcomes, ignored large integers,
transport/document/parse failures, exact record/nested maxima and one-over
budgets, combined notes, UTF-8 identifiers, metadata/string bounds and whole-
report refusal with no partial findings or declared records. Sixteen actual-WASM
refusal outcomes match native. Actual WASM memory maximum is 64 MiB.

Browser resource budgets: 1 MiB request, 256 KiB document, 256 each subjects,
relationships, systems and claims; 1,024 rules and notes, 2,048 active-system and
basis references, 4,096 evidence references, globally summed across records.
All identifiers are capped at 256 UTF-8 bytes; other strings at 16 KiB. Ignored
metadata permits 1,024 paths of up to 4,096 bytes; full reports are capped at
2 MiB. Refusals never export partial findings/claims or assert native invalidity;
use the native CLI for larger input.

Preserve plural kinship systems: no universal biological tree, legal inheritance,
ritual legitimacy, genealogical truth, narrative/game/economic/geographic outcome,
rubric score, source authentication or consumer adoption approval follows.
Native unchecked evidence contents, system evidence presence, duplicate rule ids,
self/cyclic relationships, empty basis and active-system scope stay unchecked
where original code leaves them unchecked. Unknown metadata is disclosed through
serde_ignored without JSON Value coercion or typed-schema source roundtrip.

Core CI pins reviewed source and guards event-time plus live upload-time privacy.
Its diagnostic artifact is not a finished reader demo or final source/notices-
qualified delivery. No Pages permission/public upload is added. Retain original
MIT software/ordinary technical docs, CC BY-NC 4.0 original content, prior grants
and third-party terms. Final source must preserve original Git LICENSE bytes.
LUCIA/CANON/RITE/CERES/PORTO/BANISH retain interpretation, identity, legitimacy,
economics, geography and mechanics; publisher layers remain external. No new
GEDCOM, general graph database, runtime simulation or shared extraction is added.


## Browser and final private artifact

```sh
python browser/kinship-workbench/build-preview.py --bindgen /path/to/wasm-bindgen
cd browser/kinship-workbench
npm ci --ignore-scripts
npx playwright install chromium
npm run test:browser
cd ../..
```

The preview target/kinship-prototype/GENES includes a development source ZIP of
the worktree, marked dirty when appropriate. Commit all changes and build a
fresh preview from clean source before final packaging:

```sh
python browser/kinship-workbench/package-private.py
python browser/kinship-workbench/verify-package.py
python browser/kinship-workbench/verify-source.py --bindgen /path/to/wasm-bindgen
```

Final target/kinship-release/GENES preserves every exact committed Git blob,
original modes/hashes, fixed source ZIP entry timestamps and split LICENSE bytes.
Original native/browser Cargo notices, Rust runtime licences/copyright, complete
inventory and provenance remain accessible. Source replay extracts to the system
temporary directory, proves it is outside Git, hashes all files and recompiles
first-party Rust under a distinct native test profile. It requires three original
tests, ten adapter tests, all 94 CLI/native/WASM outcomes, sixteen refusals and
31 browser cases; cached tests from another checkout cannot stand in for source.

Browser checks exercise all 110 worker responses, original/current/rejected byte
custody, exact findings/report exports, warning/error/ignored metadata, UTF-8/BOM/
CRLF, native errors/refusals, real startup/compute/file/example deadlines,
cancel/restart/stale fences, keyboard/mobile, inert text, no upload and reload
non-persistence. Declared systems/claims keep supplied order, all five claim
statuses, no ranking/winner and inert labels/consequences. Edits and report
refusals clear every old declared row. No parsed summary replaces source bytes.

Only a complete successful private workflow uploads kinship-workbench-private-demo;
diagnostics stay separate. It pins reviewed source and rechecks live privacy
before either upload. For a qualified run, authenticate with GENES access:

```sh
gh run download RUN_ID --repo giodl73-repo/GENES --name kinship-workbench-private-demo --dir /path/to/private-genes-artifact
python browser/kinship-workbench/verify-package.py --site /path/to/private-genes-artifact/GENES
python -m http.server 8784 --directory /path/to/private-genes-artifact --bind 127.0.0.1
```

Open http://127.0.0.1:8784/GENES/. Compare every served byte using verify-package.py
with the downloaded --site and --base-url http://127.0.0.1:8784/GENES/.
Keep source/content private; see SOURCE-SCOPE.md. No cross-platform binary,
physical performance, genealogy/kinship/legal/ritual authority or consumer
approval is claimed. Rebuild and requalify expired artifacts when needed.
