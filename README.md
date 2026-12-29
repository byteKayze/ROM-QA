<p align="center">
  <img src="docs/banner.svg" alt="ROM QA: read-only Android firmware evidence" width="100%">
</p>

# ROM QA

[Русская документация](README.ru.md) · [Download Windows x64 EXE](https://github.com/byteKayze/ROM-QA/releases/download/v0.2.0/romqa-windows-x64.exe) · [Linux x64](https://github.com/byteKayze/ROM-QA/releases/download/v0.2.0/romqa-linux-x64) · [Releases & SHA-256](https://github.com/byteKayze/ROM-QA/releases/tag/v0.2.0)

A small, native Rust command-line tool for **before/after Android firmware QA**. Capture advertised platform evidence, compare stock and GSI/custom ROM snapshots, then annotate real manual hardware tests. Export a dependency-free Markdown matrix for issue reports and CI review.

It does not flash, root, reboot, install packages, change settings, request permissions, or infer working hardware from feature flags.


## Release 0.2.0 — offline bilingual review workflow

**Available in the published 0.2.0 downloads above.**
The existing snapshot format remains version 1. No Android access is needed for review.

```sh
romqa --help --lang ru
romqa checks --lang ru
romqa wizard demo-local/after.rqa --out reviewed.rqa --lang ru
romqa brief demo-local/before.rqa reviewed.rqa --lang ru --out review.txt
```

The wizard supports English (`--lang en`, default) or Russian (`--lang ru`):
1–5 explicitly record one status, n/b navigate, g N jumps to a check, l lists marks, s previews and asks for confirmation, q cancels. No automatic PASS. A save needs the explicit confirmation; cancel/EOF exits 6 without output. Redirected input is refused unless you explicitly add `--plain`. Both interactive and plain modes use line-oriented input and no ANSI animations; suitable for screen readers and ordinary terminals.

The compact review brief only includes fixed labels, counts and source categories, with clear synthetic/non-comparable warnings. No raw property values, arbitrary identifiers or input filenames enter the brief. The human-declared test statuses are not independently validated; feature flags never imply working hardware. Use the full Markdown report for engineering detail, and review the compact brief before sharing.

Existing capture/show/compare/mark behavior and strict exit codes remain unchanged. The wizard, check descriptions, help and brief have both languages; the original engineering report remains English. [Synthetic Russian review example](demo/review-ru.txt).

## Workflow

1. Install official [Android SDK Platform Tools](https://developer.android.com/tools/releases/platform-tools). On your own authorized device, enable debugging and explicitly choose a transport from `adb devices`.
2. Collect baseline evidence, perform your real physical tests and record the results.
3. Separately install or boot the intended firmware using your established safe workflow; ROM QA has no firmware-changing commands.
4. Collect candidate evidence with the same explicit transport and perform the same tests.
5. Export the matrix, review its metadata, and attach it to the relevant project report.

```sh
romqa capture --serial YOUR_DEVICE_SELECTOR --out stock.rqa
romqa mark stock.rqa --set wifi=pass --set vibration=pass --out stock-tested.rqa
romqa capture --serial YOUR_DEVICE_SELECTOR --out candidate.rqa
romqa mark candidate.rqa --set wifi=pass --set vibration=fail --out candidate-tested.rqa
romqa compare stock-tested.rqa candidate-tested.rqa --out report.md --strict
```

All filenames must be new for write commands. The original snapshots remain unchanged. Shell examples are placeholders, not actual device identifiers.

Try it without Android:

```sh
romqa demo
mkdir demo-local
romqa demo --dir demo-local
romqa show demo-local/after.rqa
romqa checks
```

The included [synthetic comparison](demo/comparison.md) deliberately demonstrates a feature advertisement loss, missing observations, and a manual regression. It is not a real phone result.

## Evidence contract

| Layer | What is measured | What it cannot establish |
|---|---|---|
| ADB transport | Explicit selector is in `device` state at beginning/end | Android fully booted, stable or functional |
| Properties | 16 individual, allowlisted values including vendor/device/build, SDK, patch, ABI and boot-completed | Physical unit identity, certification, kernel/HAL functionality |
| PackageManager | 14 fixed feature IDs present/absent in a successfully parsed feature listing | Actual camera, calls, sensors, GPS, NFC or Wi-Fi operation |
| Manual matrix | 18 explicit checks with procedures and human-entered states | Automatic or independently verified certification |

`ADVERTISED` and `NOT ADVERTISED` refer only to the listing received, which may be incomplete but look syntactically valid. An error, timeout, malformed listing or empty output becomes unknown, not absent. Properties are observed strings, not readiness or security claims. A snapshot is sequential, not atomic; the collector rechecks vendor device/model, build ID and boot-completed and rejects an observed change.

Manual statuses: `pass`, `fail`, `unknown`, `not-tested`, `not-applicable`. Default is `not-tested`. Never enter PASS without carrying out the stated test. Procedures guide authorized manual checks, not operations performed by this program.

Vendor device, vendor model and vendor manufacturer must all match as hints before identifying deltas. A generic system product label can change under GSI. Matching hints do **not** prove the same physical phone. Different/insufficient hints or mixed synthetic/live-input provenance suppress comparison claims and retain raw before/after values.

### CI exit codes

| Code | Meaning |
|---:|---|
| 0 | Command completed; in strict compare, configured evidence gates found no known negative or pending feature/manual or boot/build evidence |
| 2 | Invalid argument, input, output or capture transport |
| 3 | Strict compare: feature advertisement loss or candidate manual FAIL |
| 4 | Strict compare: distinct or insufficient vendor identity hints |
| 5 | Strict compare: mixed provenance or unresolved feature/manual or boot/build evidence |

Without `--strict`, compare writes a report and exits 0 even for negative evidence. With `--strict --out`, the report is still saved for inspection. Exit 0 is **not** a compatibility guarantee.

## Privacy and operational limits

- No automatic device discovery or selection; every device command uses exactly `adb -s <selector>`. The selected serial is never intentionally written to snapshots or echoed in application errors.
- No unrestricted `getprop`, package lists, accounts, logs, network identifiers, IMEI, location or file contents. Only individual fixed property names and fixed feature evidence are retained. The selected serial is redacted from observed properties (case-insensitive substring). Raw stdout and stderr are not exported.
- **Not anonymous:** custom ROM property values may contain identifiers (e.g. custom build strings). Review the generated snapshot or report before sharing. Neither device identity hints nor user-edited snapshot files are cryptographically authenticated. Use a trustworthy Platform Tools binary.
- Per-command timeout 100–10000 ms (default 3000 ms), 64 KiB stdout / 8 KiB stderr limits. Exits or malformed outputs produce explicit unknown reasons. Capture uses 23 sequential read-only commands in the normal path (2 transport checks, 16 properties, 1 feature listing, 4 stability checks).
- Output uses exclusive creation, never overwrites existing files or symlinks. Each output is independent, not a transactional group; disk errors may leave incomplete output, which the parser rejects. No automatic deletion.

## Build and verification

Rust 1.85+; zero runtime dependencies apart from ADB for live capture.

```sh
cargo build --release --locked --offline
cargo test --locked --offline
# Linux: runs fake ADB and CLI in real subprocesses, no physical device:
python3 tests/cli_test.py target/release/romqa
```

See [0.2.0 release QA evidence](docs/QA-0.2.0.md), [0.1.0 QA evidence](docs/QA.md), [snapshot format](docs/FORMAT.md), and [build notes](docs/BUILD.md). [Native CI 52520345063](https://github.com/byteKayze/ROM-QA/actions/runs/52520345063) passed on Linux, Windows Server 2025 and macOS: 43 Rust tests each; Linux 45/45 CLI and 36/36 review, macOS 36/36 review, Windows 33/33 review (POSIX-only PTY omitted). Exact shipped Linux binary independently passed 45/45 + 36/36. No physical Android device was tested.

## References

* [Official Android Debug Bridge documentation](https://developer.android.com/tools/adb)
* [Android PackageManager feature definitions](https://developer.android.com/reference/android/content/pm/PackageManager)
* [AOSP PackageManagerShellCommand source](https://android.googlesource.com/platform/frameworks/base/+/main/services/core/java/com/android/server/pm/PackageManagerShellCommand.java)
* [AOSP Dynamic System Updates](https://source.android.com/docs/core/ota/dynamic-system-updates)

ROM QA is an independent utility, not an Android certification or installation tool. MIT license.
