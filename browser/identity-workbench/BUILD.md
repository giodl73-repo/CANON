# Private identity workbench

Status: native/WASM/browser, exact source/notices packaging and outside-Git
source replay gates are implemented. Admit a specific private artifact only
after its successful workflow, source replay and authenticated download/hash
checks; inspect its build.json and inventory.json. This is not a public Pages
release or permission to disclose private source/content.

Use Rust 1.95.0 with the `wasm32-unknown-unknown` target, Python 3.11+, Node.js 22+
and `wasm-bindgen-cli` exactly 0.2.127. From the repository root:

```sh
cargo +1.95.0 test --workspace --locked
cargo +1.95.0 test --manifest-path browser/identity-workbench/Cargo.toml --all-targets --locked
cargo +1.95.0 clippy --manifest-path browser/identity-workbench/Cargo.toml --all-targets --locked --no-deps -- -D warnings
python browser/identity-workbench/build-core.py --bindgen /path/to/wasm-bindgen
```

Set `CARGO_TARGET_DIR` to reuse a build cache. Generated bindings and controls
stay in ignored `.cache/`; neither the core nor the CLI is replaced. The request
is `{"document":"<original CANON JSON text>"}`. The native control binary reads
that request from stdin; `evaluate` receives the same string in WASM.

The core builder guards fourteen original source/fixture/pin/license entries and
the frozen 35-case CLI control file. All shared native dependency versions are
retained in the standalone browser lockfile. It compares complete reports with
original native findings or exact parse-error debug strings and replays all
original stdout/stderr/exit controls. It then executes the actual compiled WASM,
compares those 35 whole responses, and checks seven resource-refusal responses
including the oversized complete-report path. The actual module memory maximum
is checked as 64 MiB. No cross-platform binary identity is claimed.

The native CLI uses exit 1 for both findings with errors and parse failures.
Distinguish its structured stdout from stderr; exit code alone is insufficient.
Warning-only findings remain native warnings with no native errors. Unknown
schema metadata remains ignored by the native deserializer and is separately
listed through `serde_ignored`; the supplied document is not reconstructed or
normalized. Findings exports preserve the exact Rust serialization.

Browser admission is additional to native validity: 256 KiB document, 1 MiB
request, 256 entities/events, 1,024 aliases/notes, 2,048 participants, 4,096
evidence references, identifiers up to 256 UTF-8 bytes, other strings up to 16 KiB,
and complete reports up to 2 MiB. Ignored metadata has its own count/path budget.
Refusals do not export partial findings or adjudicate oversized native documents.

## Local browser preview

```sh
python browser/identity-workbench/build-preview.py --bindgen /path/to/wasm-bindgen
cd browser/identity-workbench
npm ci --ignore-scripts
npx playwright install chromium
npm run test:browser
cd ../..
python -m http.server 8776 --directory target/identity-prototype --bind 127.0.0.1
```

Open `http://127.0.0.1:8776/CANON/`. The preview retains original/current bytes,
native findings, source downloads and explicit private-distribution scope.
`build.json` identifies a dirty development snapshot until built from a clean
commit. The preview source ZIP uses the current worktree; the final source
archive must use exact committed Git blobs and preserve the original split
license. Complete artifact/notices/source-rebuild gates remain separate.

Browser checks exercise the real worker with all 35 native responses and seven
refusals, local JSON/CRLF/BOM/invalid UTF-8, exact original/current/findings exports,
source navigation, warning/error/ignored metadata distinctions, undo/restore,
read/example/startup/compute deadlines, cancellation, stale success/failure
fences, private-input non-upload, keyboard/mobile layout and unavailable-WASM
fallback. No caller evidence path or anchor is fetched.

Distribution remains private and requires CANON repository access. The workflow
fails if the repository is no longer private and has no Pages deployment or
public-upload permissions. Its current qualification artifact contains the
preview and checks; it is not the final source/notices-qualified release bundle.
Keep original split licenses and source access boundaries; see the wave plan
for the remaining private delivery gates.

## Final private artifact qualification

After committing all source changes and building the preview from a clean tree:

```sh
python browser/identity-workbench/package-private.py
python browser/identity-workbench/verify-package.py
python browser/identity-workbench/verify-source.py --bindgen /path/to/wasm-bindgen
```

The packager emits `target/identity-release/CANON/`, exact committed Git blobs
and original split-license bytes, a fixed-entry-time source ZIP, dependency and
Rust runtime notices, provenance and a complete SHA-256 inventory. It refuses a
dirty checkout or preview from another commit. See `SOURCE-SCOPE.md`.
The replay extracts into the system temporary directory, proves it is outside
Git, checks every original source hash, recompiles first-party tests under a
separate Cargo profile and rechecks six original tests, eight adapter tests,
35 original CLI controls, 35 complete native/WASM reports, seven admission
responses and all 26 browser behaviors. Cached test binaries from another
checkout cannot stand in for the extracted first-party test build.

The private workflow uploads `identity-workbench-private-demo` only after
package, source replay and final-package browser gates pass. Qualification logs
remain a separate preview-qualification artifact, including on failure. For an
actual successful run, authenticate with an account that can read private CANON:

```sh
gh run download RUN_ID --repo giodl73-repo/CANON --name identity-workbench-private-demo --dir /path/to/private-canon-artifact
python browser/identity-workbench/verify-package.py --site /path/to/private-canon-artifact/CANON
python -m http.server 8776 --directory /path/to/private-canon-artifact --bind 127.0.0.1
```

Open `http://127.0.0.1:8776/CANON/`. Keep the extracted source private. To compare
every served byte as well, run `verify-package.py` with the downloaded `--site`
and `--base-url http://127.0.0.1:8776/CANON/`. Authenticated delivery and actual
artifact verification are evidence gates, not implied by these instructions.
