# Snapshot schema v1

UTF-8, max 65,536 bytes, regular non-symlink input file. First row `ROMQA<TAB>1`; second row `source<TAB>adb|synthetic`. Exactly one row per fixed field. Field names are `prop/<name>`, `feature/<name>`, `manual/<check>`. Values must match the fixed grammar. LF and CRLF are accepted; canonical serialization uses LF. Duplicate, unknown, missing, oversized or malformed rows and unsupported versions are rejected.

* Property: `ok:<value>` (1–128 printable ASCII allowlisted characters) or `unknown:<reason>`.
* Feature: `present`, `absent` or `unknown:<reason>`.
* Manual: `pass`, `fail`, `unknown`, `not-tested`, `not-applicable`.
* Reasons: `not-collected`, `timeout`, `adb-error`, `too-large`, `invalid`, `empty`, `redacted`, `io-error`.

Exact field lists: [model.rs](../src/model.rs). No free-form notes, timestamps, serials or raw ADB output. Imported files are untrusted; valid data is still an unauthenticated assertion. Markdown escaping is applied before report rendering.

Comparison is non-comparable when three vendor identity hints are not present and equal, or source types differ. Raw observations remain visible, but regression claims are suppressed. Manual statuses never derive from the feature listing.

The 0.2.0 review wizard only changes explicit manual fields in memory and serializes the same v1 format after confirmed save. The compact brief is a separate human-readable TXT projection with fixed labels/counts and no raw property values; it is not an importable snapshot.
