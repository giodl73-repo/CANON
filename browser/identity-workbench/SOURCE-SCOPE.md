# Private source and access scope

The final source ZIP contains every tracked CANON Git blob at the recorded
commit, with exact bytes/modes, fixed ZIP entry timestamps and a per-file SHA-256
record. It excludes untracked/ignored local data, caches, node_modules and Git
administrative files. No tracked chapter, content or fixture is silently omitted.
The original LICENSE is preserved verbatim, including its original line endings.
CANON, by Gio Della-Libera: software/ordinary technical documentation MIT;
original non-software content CC BY-NC 4.0. Prior grants and third-party terms
remain intact. Cargo package license metadata describes software only.

Final demo notices cover the union of locked native and WASM Cargo dependencies,
including build macros, and original Rust runtime copyright/license files.
Node, npm, Playwright, Python, Rust compiler and wasm-bindgen CLI are external
rebuild/test tools; their executables and node_modules are not redistributed.
Generated wasm-bindgen browser glue is covered through the recorded dependency
notices. No production evidence, caller upload or external referenced file is
added to the demo; examples are synthetic and references remain inert.

Delivery requires access to the private CANON repository and its authenticated
GitHub Actions artifacts. Download the qualified artifact while authenticated,
extract it, and serve the CANON folder on 127.0.0.1. Access controls come from
GitHub artifact delivery and the owner's local computer; the static files have
no embedded authentication. Do not expose the local server on another interface.
No public Pages, visibility change or public content subset is authorized by
this delivery. Owner: giodl73-repo. Review on requests for public subsets,
visibility changes, private fixture changes or delivery-contract changes.

The development preview is not the final notices/source-qualified artifact.
Final admission additionally requires outside-Git source replay, original tests,
full native/WASM controls, browser checks and authenticated artifact hash checks.
