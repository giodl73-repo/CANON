# Private hazard-record workbench

Status: complete native/WASM/browser and source/notices/replay gates are
implemented. Admit each private package only after its successful full CI,
outside-Git replay and actual authenticated artifact/source/browser checks.
Implementation alone is not qualification. No public publication is authorized.

Requires Rust 1.95.0, wasm32-unknown-unknown, Python 3.11+, Node.js 22+ and
wasm-bindgen-cli exactly 0.2.127. From this repo root:

```sh
cargo +1.95.0 fmt --all --check
cargo +1.95.0 test --workspace --locked
cargo +1.95.0 fmt --manifest-path browser/hazard-workbench/Cargo.toml -- --check
cargo +1.95.0 test --manifest-path browser/hazard-workbench/Cargo.toml --all-targets --locked
cargo +1.95.0 clippy --manifest-path browser/hazard-workbench/Cargo.toml --all-targets --locked --no-deps -- -D warnings
python browser/hazard-workbench/build-core.py --bindgen /path/to/wasm-bindgen
```

Set CARGO_TARGET_DIR to reuse a cache. The standalone browser workspace calls
unchanged storm-core within this repo; every shared native dependency version
is retained. Original package storm-cli declares executable storm, not storm-cli.
Seven original tests, both fixtures and original source/pins/grants stay guarded.
Eight adapter tests, 115 frozen CLI stdout/stderr/exit controls and complete
native/WASM reports preserve every native finding and parse outcome. Fourteen
whole refusal outcomes match native. Exit1 may mean structured findings or parse
failure; stdout/stderr remain distinct. Direct native deserialization plus
serde_ignored and end-of-input check avoid numeric coercion or source roundtrip.

Additional browser admission: request 1 MiB/document 256 KiB; 256 each weather
systems, hazards, profiles and windows; 1,024 each signals and affected-system
handoffs; 4,096 evidence references summed across all four categories. IDs and
reference IDs: 256 UTF-8 bytes; other strings 16 KiB. Ignored metadata: 1,024 paths
of up to 4,096 bytes. Complete report: 2 MiB. Actual WASM memory maximum: 64 MiB.
No partial findings on refusal. Use native CLI for larger input.

Native validates required fields, category-specific duplicate IDs, declared
weather/hazard references and weather-signal/evidence plus hazard-handoff
warnings. Evidence contents, non-weather evidence presence, duplicate signal or
handoff entries, profile label and actual timing/lead-time/seasonality semantics
remain unchecked where original rules leave them unchecked. No forecast certainty,
climate prediction, emergency advice, safety approval, universal preparedness,
effectiveness claim, source authentication, rubric/capability promotion or consumer
adoption follows. Synthetic records are descriptions, not action guidance.

PORTO/CERES/FAUNA/FLORA/RITE/BANISH/CANON/LUCIA/TRACKER retain geography, economics,
ecology, legitimacy, mechanics, identity, interpretation and portfolio policy.
Publisher layers remain external; RLINE/SLICE and runtime extraction deferred.
Original MIT software/ordinary technical docs and CC BY-NC 4.0 original content,
prior grants and third-party terms remain intact. Final source must include raw
Git license bytes and complete dependency/runtime notices. A development demo
is not publication or adoption approval for a scenario pack or rubric gate.

Repository/source/content/artifacts stay private: authenticated STORM Actions
downloads and loopback-only serving, no Pages/source subset/visibility change.
Owner giodl73-repo; review on public-subset requests, visibility changes, private-
fixture changes or delivery-contract changes. Expired artifacts require rebuild
and requalification. Core diagnostics are not a final demo/source package.


## Browser and final private artifact

```sh
python browser/hazard-workbench/build-preview.py --bindgen /path/to/wasm-bindgen
cd browser/hazard-workbench
npm ci --ignore-scripts
npx playwright install chromium
npm run test:browser
cd ../..
```

The preview target/hazard-prototype/STORM includes a development source ZIP,
marked dirty when appropriate. Commit changes and build a clean preview before
final packaging:

```sh
python browser/hazard-workbench/package-private.py
python browser/hazard-workbench/verify-package.py
python browser/hazard-workbench/verify-source.py --bindgen /path/to/wasm-bindgen
```

Final target/hazard-release/STORM preserves every Git blob/mode, fixed source
ZIP timestamps, split grants and complete dependency/runtime notices. Source
replay extracts into system temporary storage outside Git, hashes every file and
recompiles first-party Rust under a distinct native test profile. It requires
seven original tests, eight adapter tests, all 115 CLI/native/WASM reports,
fourteen refusals and 29 browser cases. Browser tests exercise all 129 worker
outcomes, own UTF-8/BOM/CRLF source custody, independent exports, real startup/
compute/file/example deadlines, cancellation/restart/stale fences, inert text,
no input/evidence upload or storage, keyboard/mobile and native-unchecked fields.
Complete-report refusal clears old findings and retains original/current bytes.

Only a successful full private workflow uploads hazard-workbench-private-demo;
diagnostics stay separate. It pins reviewed source and checks event-time/live
upload privacy. Authenticate with STORM repository access:

```sh
gh run download RUN_ID --repo giodl73-repo/STORM --name hazard-workbench-private-demo --dir /path/to/private-storm-artifact
python browser/hazard-workbench/verify-package.py --site /path/to/private-storm-artifact/STORM
python -m http.server 8786 --directory /path/to/private-storm-artifact --bind 127.0.0.1
```

Open http://127.0.0.1:8786/STORM/. Compare every served byte with verify-package.py
using the downloaded --site and --base-url http://127.0.0.1:8786/STORM/.
Keep source/content private; see SOURCE-SCOPE.md. No cross-platform binary,
physical-device performance, forecasting/emergency/safety authority or consumer
approval is claimed. Rebuild/requalify expired artifacts.
