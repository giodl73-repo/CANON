# Private plant-record workbench

Status: native/WASM/browser and final source/notices/replay gates are implemented.
Admit a specific private demo only after its complete successful workflow,
outside-Git source replay and actual authenticated download/byte checks. Inspect
build.json and inventory.json; implementation alone is not qualification. No
public Pages, visibility change or public source/content subset is authorized.

Use Rust 1.95.0, wasm32-unknown-unknown, Python 3.11+, Node.js 22+ and
wasm-bindgen-cli exactly 0.2.127. From the repo root:

```sh
cargo +1.95.0 fmt --all --check
cargo +1.95.0 test --workspace --locked
cargo +1.95.0 test --manifest-path browser/plant-workbench/Cargo.toml --all-targets --locked
cargo +1.95.0 clippy --manifest-path browser/plant-workbench/Cargo.toml --all-targets --locked --no-deps -- -D warnings
python browser/plant-workbench/build-core.py --bindgen /path/to/wasm-bindgen
```

The adapter calls the unchanged flora_core::validate_document. Native manifests/
lock, source/tests/fixtures/grants and doctrine are hash-guarded. Shared native
dependency versions stay pinned in the standalone browser lockfile. No Rust build
correctness depends on TRACKER-relative paths: flora-core is inside this repo.
Set CARGO_TARGET_DIR for a reusable build cache; generated controls/bindings stay
in ignored .cache/. The native CLI executable is flora-cli (flora-cli.exe on
Windows), as declared by its Cargo package.

Request: {"document":"<unchanged JSON text>"}. The native control executable reads
it from stdin; evaluate receives the same text in WASM. All 66 complete responses
match native, covering all five original fixtures, all 9 plant roles, 8 growth
kinds and 9 use categories, every validation branch, ignored metadata/large
integers, native-unchecked evidence contents and nested duplicates, Unicode and
native parse errors. Original CLI stdout/stderr/exit controls were captured twice
before introducing the adapter and are independently replayed by the builder.
Both accepted/failure proof-depth fixtures retain native behavior, including
exit 1 with duplicate_plant_id for the invalid fixture. Exit 1 can also mean a
native JSON parse failure; distinguish stdout/stderr rather than exit alone.

Eight adapter tests retain warning-only outcomes, ignored metadata without JSON
Value coercion, transport/native parse distinction, Unicode bytes, exact admitted
record maxima, one-over/combined-record counts, ignored field/path budgets and
complete-report refusal with no partial findings. Twelve complete native/WASM
refusal outcomes cover each resource constraint. Actual WASM memory maximum is
64 MiB; there are no numerical loop-driver fields in this native schema.

Browser admission limits: 1 MiB request, 256 KiB document, 256 plants, 1,024 each
habitats/cycles/uses_or_threats globally summed across plants, 4,096 references,
256 UTF-8 bytes for all identifiers and 16 KiB for other strings. Ignored metadata
permits 1,024 paths of up to 4,096 bytes each. Complete reports are capped at
2 MiB. These are browser resource rules, not new native validity rules; use the
native CLI for larger documents.

Unknown fields retain native ignored semantics and are separately disclosed
through serde_ignored without reconstructing source through the typed schema
or JSON Value coercion. Evidence field contents and nested-ID uniqueness remain
unchecked where native rules leave them unchecked. No botanical/biological
validity, habitat-fit verification, farming/forest/botany/medicine/disease
simulation, medicinal guidance, generic yields, rubric scores, capability
promotion, source authentication or consumer-fit/adoption follows. Registry
availability is not plant authority; downstream outcomes stay with their owners.

Distribution remains private through FLORA repository/Actions access and
loopback-only serving. The core workflow pins reviewed source, checks event-time
privacy and rechecks live privacy immediately before diagnostic upload. No Pages
permissions or public upload are added. The core artifact is not a finished demo
or full source/notices-qualified delivery. Keep original MIT software/ordinary
technical docs, CC BY-NC 4.0 content, prior grants, attribution and third-party
terms. Original Git LICENSE bytes must be preserved in final source packaging.


## Browser and final private artifact

```sh
python browser/plant-workbench/build-preview.py --bindgen /path/to/wasm-bindgen
cd browser/plant-workbench
npm ci --ignore-scripts
npx playwright install chromium
npm run test:browser
cd ../..
```

The preview is under target/plant-prototype/FLORA; its development source ZIP
describes the worktree with a dirty flag when appropriate. For final packaging,
commit all changes and build a fresh preview from a clean checkout:

```sh
python browser/plant-workbench/package-private.py
python browser/plant-workbench/verify-package.py
python browser/plant-workbench/verify-source.py --bindgen /path/to/wasm-bindgen
```

The final target/plant-release/FLORA package preserves every exact committed Git
blob, original modes/hashes and split LICENSE bytes, a fixed-entry-time source
ZIP, original native/browser dependency and Rust runtime notices, build provenance
and a complete inventory. Source replay extracts to the system temporary folder,
proves it is outside Git, hashes every source file and recompiles first-party
Rust under a distinct native test profile. It checks five original tests, eight
adapter tests, all 66 CLI/native/WASM outcomes, twelve refusals and 28 browser
cases. Cached test binaries from another checkout cannot stand in for extracted
first-party tests. Original proof-depth accepted/failure fixtures retain native
CLI results and publisher registry metadata stays bounded availability.

Browser cases exercise the actual worker with all 78 complete response controls,
own input/edit/restore/undo, exact original/current/finding/report exports,
UTF-8/BOM/CRLF, invalid/empty/native-warning/error/metadata cases, inert text/refs,
no upload, reload non-persistence, deadlines/cancel/restart, stale reads/results/
failures, keyboard/mobile and source/download fallback without WASM. Natively
unchecked evidence and duplicate habitat IDs stay supplied, not promoted.

The workflow uploads plant-workbench-private-demo only after preview, package,
source replay and final-browser gates. It pins the reviewed source head and
checks live repository privacy before either upload; diagnostics remain separate.
For a successful qualified run, authenticate with private FLORA access:

```sh
gh run download RUN_ID --repo giodl73-repo/FLORA --name plant-workbench-private-demo --dir /path/to/private-flora-artifact
python browser/plant-workbench/verify-package.py --site /path/to/private-flora-artifact/FLORA
python -m http.server 8781 --directory /path/to/private-flora-artifact --bind 127.0.0.1
```

Open http://127.0.0.1:8781/FLORA/. Compare every served byte with verify-package.py
using the downloaded --site and --base-url http://127.0.0.1:8781/FLORA/.
Keep all extracted source/content private; see SOURCE-SCOPE.md. No Windows/Linux
binary identity, physical performance, botanical/medical authority or consumer
approval is claimed. Artifact expiry requires rebuilding and requalification.
