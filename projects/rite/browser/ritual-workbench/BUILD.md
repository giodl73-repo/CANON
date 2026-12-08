# Private ritual-record workbench

Status: native/WASM/browser and complete source/notices/replay gates are
implemented. Admit each private delivery only after successful full CI, outside-
Git replay and actual authenticated artifact/source/browser byte checks.
Implementation alone is not qualification; no public publication is authorized.

Requires Rust 1.95.0, wasm32-unknown-unknown, Python 3.11+, Node.js 22+ and
wasm-bindgen-cli exactly 0.2.127. From this repository root:

```sh
cargo +1.95.0 fmt --all --check
cargo +1.95.0 test --workspace --locked
cargo +1.95.0 fmt --manifest-path browser/ritual-workbench/Cargo.toml -- --check
cargo +1.95.0 test --manifest-path browser/ritual-workbench/Cargo.toml --all-targets --locked
cargo +1.95.0 clippy --manifest-path browser/ritual-workbench/Cargo.toml --all-targets --locked --no-deps -- -D warnings
python browser/ritual-workbench/build-core.py --bindgen /path/to/wasm-bindgen
```

Set CARGO_TARGET_DIR to reuse a cache. Standalone browser Cargo workspace calls
unchanged rite-core within this repo, with every native dependency version
retained. Original CLI binary is rite-cli; no CLI rename. Native tests include
two core tests and two authority/consumer policy tests. Original proof script
and all four fixtures retain outcomes. Eight adapter tests and all 81 frozen
original CLI controls independently verify exact stdout/stderr/exit and full
native/WASM responses. Thirteen complete native/WASM refusals contain no partial
findings. Unknown fields retain native ignored semantics with separate paths;
input is not reconstructed through JSON Value or a typed-schema roundtrip.

Bounds are additional browser admission rules, not changes in native validity:
request 1 MiB, document 256 KiB; 256 rites; 1,024 each obligations, taboos, sacred
places and calendar events; 4,096 evidence references. Nested counts are global
across all rites. Every ID has a 256 UTF-8 byte limit and other strings 16 KiB.
Ignored metadata permits 1,024 paths of up to 4,096 bytes; whole reports 2 MiB.
Actual module memory maximum is 64 MiB. Use native CLI for larger records.

The core validates required fields, duplicate rite IDs, and missing obligation/
evidence warnings. Evidence contents, nested ID uniqueness, calendar timing and
activation/access semantics remain unchecked. A passing document establishes no
religious truth, theology, law, adjudication, prescription, historical meaning,
source authenticity, rubric/capability promotion, consumer adoption or release
approval. Consumer probes prove artifact fit only. BANISH/LUCIA/CANON/PORTO/
CERES/MAXIM retain mechanics, interpretation, identity, geography, economics and
synthesis. PROOF/CROP/PEBBLE/FLETCH retain publisher ownership; RLINE/SLICE and
runtime extraction remain deferred.

Repository/source/content/artifacts stay private: authenticated RITE Actions
downloads and loopback-only serving, no Pages or visibility change. Owner:
giodl73-repo; review on public-subset requests, visibility changes, private-
fixture changes or delivery-contract changes. Expired artifacts require rebuild
and requalification. Core diagnostics are not a final demo/source package.
Preserve original MIT software/ordinary technical documentation, CC BY-NC 4.0
original content and prior/third-party grants; final source must preserve raw Git
LICENSE bytes plus complete dependency/runtime notices.


## Browser and final private artifact

```sh
python browser/ritual-workbench/build-preview.py --bindgen /path/to/wasm-bindgen
cd browser/ritual-workbench
npm ci --ignore-scripts
npx playwright install chromium
npm run test:browser
cd ../..
```

The preview target/ritual-prototype/RITE includes a development source ZIP,
marked dirty when appropriate. Commit changes and build a clean preview before
final packaging:

```sh
python browser/ritual-workbench/package-private.py
python browser/ritual-workbench/verify-package.py
python browser/ritual-workbench/verify-source.py --bindgen /path/to/wasm-bindgen
```

Final target/ritual-release/RITE preserves every committed Git blob and mode,
fixed ZIP entry timestamps, split grants and complete dependency/runtime notices.
Source replay extracts to system temporary storage outside Git, hashes every
file and recompiles first-party Rust under a distinct native test profile. It
requires four original tests, eight adapter tests, all 81 CLI/native/WASM reports,
thirteen refusals and 29 browser cases. Browser coverage includes all 94 worker
outcomes, real deadlines/cancel/restart/stale fences, UTF-8/BOM/CRLF byte custody,
inert text, no input/evidence upload or storage, native unchecked semantics,
keyboard and 390px layout. Refusals clear old findings while retaining input.

Only a complete successful private workflow uploads ritual-workbench-private-demo;
diagnostics stay separate. It pins reviewed source and rechecks live privacy
before upload. Authenticate with RITE repository access:

```sh
gh run download RUN_ID --repo giodl73-repo/RITE --name ritual-workbench-private-demo --dir /path/to/private-rite-artifact
python browser/ritual-workbench/verify-package.py --site /path/to/private-rite-artifact/RITE
python -m http.server 8785 --directory /path/to/private-rite-artifact --bind 127.0.0.1
```

Open http://127.0.0.1:8785/RITE/. Compare all served bytes with verify-package.py
using the downloaded --site and --base-url http://127.0.0.1:8785/RITE/.
Keep source/content private; see SOURCE-SCOPE.md. No cross-platform binary,
physical-device performance, religious/cultural/legal authority or consumer
approval is claimed. Rebuild/requalify expired artifacts.
