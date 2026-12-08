# Private animal-record workbench

Status: native/WASM/browser and final source/notices/replay gates are implemented.
Admit an individual private demo only after its complete successful workflow,
outside-Git source replay and actual authenticated download/byte checks. Inspect
its build.json and inventory.json; implementation alone is not qualification.
No public Pages, visibility change or public source/content subset is authorized.

Use Rust 1.95.0, wasm32-unknown-unknown, Python 3.11+, Node.js 22+ and
wasm-bindgen-cli exactly 0.2.127. From the repository root:

```sh
cargo +1.95.0 fmt --all --check
cargo +1.95.0 test --workspace --locked
cargo +1.95.0 test --manifest-path browser/animal-workbench/Cargo.toml --all-targets --locked
cargo +1.95.0 clippy --manifest-path browser/animal-workbench/Cargo.toml --all-targets --locked --no-deps -- -D warnings
python browser/animal-workbench/build-core.py --bindgen /path/to/wasm-bindgen
```

The standalone adapter uses the unchanged in-repository fauna-core; it has no
TRACKER-relative source dependency. Native workspace manifests/lock, tests,
fixtures, licences and doctrine stay hash-guarded. All shared native dependency
versions remain pinned in the browser lockfile. Set CARGO_TARGET_DIR to reuse a
build cache. Generated controls/bindings stay in ignored .cache/.

The request is {"document":"<unchanged JSON text>"}. The native control program
reads it from stdin; evaluate receives the same text in WASM. Full report strings
match across 64 cases covering all five existing fixtures, every enum variant,
all native finding branches, ignored metadata/large integers, natively unchecked
evidence contents and nested duplicates, Unicode and native parsing failures.
Frozen original CLI stdout/stderr/exit outcomes were captured twice before the
adapter; the builder independently rechecks all of them with the unchanged CLI.
The executable is fauna-cli, as declared by Cargo's package, not a renamed binary.

Twelve refusal cases cover transport/document bytes, species/nested counts,
Unicode identifier bytes, other strings, ignored count/path budgets and whole
report size. Eight adapter tests additionally check admitted maxima, one-over
boundaries and counts summed across species. The actual WASM memory maximum is
64 MiB. The adapter never exports partial findings on refusal.

Browser admission limits: 1 MiB request, 256 KiB document, 256 species, 1,024 each
habitats/behaviors/pressures and 4,096 evidence references, globally summed across
species. All identifiers including document/source ids are capped at 256 UTF-8
bytes; other strings at 16 KiB. Ignored metadata permits 1,024 paths of at most
4,096 bytes each. Complete reports are capped at 2 MiB. These are additional
browser resource rules, not new native validity rules; use the native CLI for
larger inputs.

Native errors/warnings retain their exact meanings and finding strings. Exit 1
can mean structured native validation errors or a native JSON parse failure;
compare stdout/stderr rather than using exit status alone. Unknown source fields
remain ignored natively and are disclosed separately through serde_ignored,
without reconstructing source through serde_json::Value or the typed schema.
Evidence field contents and nested-id uniqueness are not authenticated/checked
where the original validator does not check them. No ecological simulation,
biological fitness, quality-rubric score, supported-capability promotion, source
verification, consumer fit/adoption, downstream mechanics or publication approval
follows from a clean report. Original candidate capabilities remain proposals.

The existing Windows proof-depth script is retained verbatim and passes on the
baseline. Its accepted/invalid fixtures also run through the 64 portable CLI
controls; hosted native parity does not claim that Windows path syntax is a
portable shell contract. The original MIT software/ordinary technical docs and
CC BY-NC 4.0 original content grants, attribution and third-party terms remain.

Distribution stays behind private FAUNA repository/Actions access. The core
workflow pins the reviewed commit, guards event-time privacy and rechecks live
repository privacy immediately before any diagnostic upload. It has no Pages
permissions or public upload. A core qualification artifact is not a finished
reader demo, complete source/notices bundle or closed private exception; the
remaining gates are in context/waves/2026-11-02-private-animal-workbench/WAVE.md.


## Browser and final private artifact

```sh
python browser/animal-workbench/build-preview.py --bindgen /path/to/wasm-bindgen
cd browser/animal-workbench
npm ci --ignore-scripts
npx playwright install chromium
npm run test:browser
cd ../..
```

The local preview is under target/animal-prototype/FAUNA and its development
source ZIP describes the worktree, including a dirty flag when appropriate.
For final source, commit all changes and build from a clean checkout:

```sh
python browser/animal-workbench/package-private.py
python browser/animal-workbench/verify-package.py
python browser/animal-workbench/verify-source.py --bindgen /path/to/wasm-bindgen
```

The final package target/animal-release/FAUNA contains every exact committed Git
blob, fixed source ZIP entry timestamps, original modes/hashes and split licence,
original native/WASM dependency and Rust runtime notices, provenance and a complete
inventory. Source replay extracts into the system temporary directory, proves it
is outside Git and checks all file hashes. A distinct native test profile and
first-party recompilation prevent cached binaries from another checkout standing
in for extracted tests. It checks four original tests, eight adapter tests, all
64 original CLI/full native-WASM outcomes, twelve refusals and 28 browser cases.
Browser checks cover the real worker and own inputs, independent originals,
invalid/empty/warning/error/metadata states, exact exports, deadlines/cancellation/
restart, stale reads/results/failures, mobile/keyboard, inert references, no
upload, reload non-persistence and natively unchecked evidence/nested IDs.

The private workflow uploads animal-workbench-private-demo only after package,
source replay and final-package browser gates. It pins the reviewed source head
and rechecks live repository privacy immediately before either artifact upload.
Diagnostics are separate. For a successful qualified run, authenticate to FAUNA:

```sh
gh run download RUN_ID --repo giodl73-repo/FAUNA --name animal-workbench-private-demo --dir /path/to/private-fauna-artifact
python browser/animal-workbench/verify-package.py --site /path/to/private-fauna-artifact/FAUNA
python -m http.server 8778 --directory /path/to/private-fauna-artifact --bind 127.0.0.1
```

Open http://127.0.0.1:8778/FAUNA/. Compare every served byte with verify-package.py
using the downloaded --site and --base-url http://127.0.0.1:8778/FAUNA/.
Keep all extracted source/content private. See SOURCE-SCOPE.md. Runtime binaries
may differ across Windows/Linux builds; exact source bytes and full output parity
are checked without claiming cross-platform binary identity or performance.
