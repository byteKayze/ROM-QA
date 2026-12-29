# Verification — 0.1.0

Developer verification on Linux x86-64, Rust 1.85.1:

* **33/33 Rust unit tests:** schema round-trip/rejection, bounded/strict parsers, serial validation/redaction, feature version grammar, comparison identity, mixed evidence, manual states and strict exit semantics.
* **45/45 real CLI subprocess tests:** fake ADB only, explicit target checks, safe fresh output, duplicate/unknown fields, malformed and oversized snapshots, FIFO/symlink handling, timeout/stream caps/inherited pipes, serial and stderr redaction, invalid/empty/error feature lists, offline/unauthorized, observed build instability, strict all-clear/pending/different/mixed/boot evidence.
* A separate root QA pass independently exercised **9/9 hostile fake-ADB cases** and reran **45/45 CLI checks** on the final candidate. Earlier independent reviewer exercised 43 assertions on the prior candidate and supplied findings corrected in final code (feature grammar, FIFO input, unstable transport, identity suppression and incomplete evidence).
* Interactive terminal preview was launched under a real Linux PTY with 100 columns and inspected: aligned property/feature/manual tables, explicit synthetic/source warnings and delta labels.
* Linux x64 and Windows GNU x64 artifacts built from the same source with warnings denied. SHA-256 manifest provided. Linux binary executed; Windows PE file type verified, not native execution.

Reproduce:

```sh
cargo test --locked --offline
cargo build --release --locked --offline
python3 tests/cli_test.py target/release/romqa
COLUMNS=100 script -qec 'target/release/romqa demo' /dev/null
```

All inputs are synthetic. No real device, physical hardware tests, Windows/macOS native execution, remote CI run or compatibility certification was performed. No public repository was created by this build.
