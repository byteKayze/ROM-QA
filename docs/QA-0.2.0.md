# Verification — candidate 0.2.0

This candidate extends the public 0.1.0 source and the already-published Russian documentation at base commit 4097e877bcd8f76bad935d9fa5d8d85ce59290e3. Snapshot schema is still v1. The capture collector, manual IDs, comparison engine, and strict exit codes 0/2/3/4/5 are unchanged.

## Linux x64

- **43/43** Rust tests passed (33 baseline plus 10 new localization/wizard/brief tests).
- **45/45** baseline CLI integration checks passed. Fake ADB subprocesses only.
- **36/36** new offline review checks passed via real subprocesses, including a real PTY interaction in Russian (navigate, mark, confirm save) and cancellation. The suite also verifies explicit plain redirected mode, EOF without save, rejected control/oversized input, original snapshot unchanged, untouched 46 fields, no overwrite or dangling symlink, backward-compatible v1 and old show command, both languages, synthetic source warnings, incomparable gating, arbitrary property values excluded from the brief, UTF-8 output.
- Separate parent QA ran real PTY save/cancel and pipe refusal, independently confirming a single manual change and the source unchanged. No actual Android commands in review workflow (test runs with PATH containing no ADB).
- Linux and Windows GNU binaries built from the same Rust source with warnings denied; Windows cross-compiled PE artifact not executed natively here.

Reproduce:

```sh
cargo test --locked --offline
cargo build --release --locked --offline
python3 tests/cli_test.py target/release/romqa
python3 tests/review_test.py target/release/romqa
romqa brief demo/before.rqa demo/after.rqa --lang ru
```

The existing native Linux/Windows/macOS GitHub CI matrix is extended to run the new plain-mode suite on all runners. POSIX runners additionally run PTY checks. Candidate remote CI has not yet been executed; previous 0.1.0 CI is not evidence for this candidate.

No real device, physical hardware tests, native Windows/macOS execution or verification of human declarations occurred. The included examples are synthetic.
