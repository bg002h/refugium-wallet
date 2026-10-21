# Whole-diff review: refugium-wallet PR #37 (fix/deny-pin)

Scope: `git diff origin/main...HEAD` (16534f0, f805004). Question: does the PR do
exactly ruling A (Brian, 2026-10-21) without weakening the policy gate further?

**Result: 0 Critical / 0 Important / 1 Minor / 0 Nit.** The PR does what the
ruling says and nothing more.

## Checks run

| Check | How | Result |
| --- | --- | --- |
| Pinned rev exists upstream, date | `gh api repos/rustsec/advisory-db/commits/e6f94f37...` | exists; committer date 2026-10-20T19:24:19Z (= 21:24:19 +0200); `compare e6f94f37...main` = identical (it is upstream `main` HEAD) |
| Pin rev in local clone | `git rev-parse HEAD` in target/advisory-dbs/advisory-db-3157b0e258782691 | e6f94f37... |
| RUSTSEC-2026-0370 | `git show <rev>:crates/zvariant/RUSTSEC-2026-0370.md` | package zvariant, `informational = "unmaintained"`, `patched = []`, url z-galaxy/zbus#2043 |
| RUSTSEC-2026-0371 | `crates/zbus_names/RUSTSEC-2026-0371.md` | package zbus_names, unmaintained, `patched = []` |
| RUSTSEC-2026-0372 | `crates/zvariant_derive/RUSTSEC-2026-0372.md` | package zvariant_derive, unmaintained, `patched = []` |
| IDs used only by those files | `git grep -l 'RUSTSEC-2026-037[0-2]' <rev>` | exactly the three files above; no other advisory or alias carries these IDs |
| Affected versions vs Cargo.lock | Cargo.lock | zvariant 5.15.0, zbus_names 4.3.4, zvariant_derive 5.15.0; `patched = []` with no `unaffected`, so every version is affected, including these |
| Other new advisories hitting the lock | `gh api compare ef6173cb...e6f94f37` added files (58), crate names grepped against Cargo.lock | only zbus_names, zvariant, zvariant_derive are in the lock (webpki-roots / rustls-webpki / webpki-root-certs from the pin commit's own message are not in the lock) |
| No other rule changed | diff | deny.toml: +8 lines inside `[advisories].ignore` only (1 comment block, 3 entries); scripts/deny.sh: only the `ADVISORY_DB_REV` line; `MAX_AGE_DAYS`, `maximum-db-staleness`, `yanked`, `[bans]`, `[sources]`, `[graph]` untouched |
| Breadth of the ignores | deny.toml | each entry is `{ id = "...", reason = ... }`, exact-ID match, the same form as RUSTSEC-2026-0192; no crate-wide or wildcard ignore, no `unmaintained = ...` scope change. A future vulnerability in these crates gets a new ID and still fails |
| Comment facts | Cargo.lock | zbus 5.19.0, accesskit_unix 0.22.1, atspi-common 0.13.0 present, as the comment says |
| Build report claims | above | old rev ef6173cb, new rev and date, the three ID/crate/version pairs, the announcement URL, "nothing else in deny.toml changed": all match |

The gate's run results (`deny.sh`, `--self-test`, codec-check, unwrap-deny exit 0)
were not re-run here; the controller runs `--self-test` itself.

## Minor

- M1: design/agent-reports/fix-deny-pin-build.md keeps its STOP-era lines ("NOT committed, NOT pushed, NO PR", "deny.toml untouched", "PR number: none") above the "Ruling A applied" section; they are stale for PR #37, though the later section says the STOP is resolved. Report-text only; no effect on the gate.
