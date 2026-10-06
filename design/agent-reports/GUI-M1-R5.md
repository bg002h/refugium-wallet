# GUI-M1-R5: review of the Minors/Nits fold (a6707a1..e77e4a5)

Counts: Critical 0, Important 0, Minor 3, Nit 2.

Gates (each run once, logs in /home/claude/logs5/): fmt rc 0; clippy rc 0; nextest 174 run, 174 passed, 4 skipped; check-unwrap-deny.sh rc 0 (self-test, planted cases, unplanted tree); bash -n clean on scripts/*.sh; both workflows load as YAML (ci: linux/windows/policy/xvfb; g13: g13); Windows-gnu clippy rc 0, 0 warnings. No "No space left" in any log. Target dir deleted.

## Item checks
- R4-M1, R3-M3, R3-M2, R4-N1/N2/N3/N4, R3-N2, R3-M4: present as described. The three mr-source tests pass with `cargo metadata --locked --offline` under nextest, so they work offline once the git checkout is fetched (ci-fetch.sh, as for the build itself). Each new test pins behaviour the diff changed, so it fails without the fix (the stand-in's furthest rule, the A9 call on step-1 picks, the receive_view override, the Arabic step number).
- g13.yml job is byte-identical to the old ci.yml job except `target/g13/diff/**` added to the artifact paths. ci.yml lost only the g13 job, plus comment-only edits ("see the g13 job" to "see g13.yml") and the Windows step rewrite. The g13 concurrency group (`g13-<pr number or ref>`, cancel-in-progress false) is separate from ci's.
- Windows pwsh step before checkout: $env:GITHUB_WORKSPACE exists before checkout and the step needs nothing from it; shell is set per step, so defaults.run bash does not interfere. Stop-Process is tolerant and the listing is not silenced. No problem found.
- 90 s deadline: one loop, box read once, exit awaited in the same deadline; ResumeThread check correct (returns previous suspend count, -1 on failure). No problem found.
- g13-repro.sh: cleanup() under `set +e` keeps the original status (INT 130, TERM 143). save_evidence paths match the script's own store layout (`$storeA$p`, `$rootB$p`, as the diffoscope block uses) and is `|| true`. No problem found.

## Findings

### Minor 1: check-unwrap-deny.sh now misses an allow that is not at the start of a line
scripts/check-unwrap-deny.sh, ALLOW_AWK (`if (line[i] !~ /^[[:space:]]*#!?\[/) continue`). The old awk matched the allow anywhere on a line; the new one only reads attributes that begin a line. Probe (old vs new hit count): `fn f(){ g(); #[allow(clippy::unwrap_used)] let x = 1; }` old=1, new=0; the same for an expression attribute `foo(#[allow(clippy::expect_used)] x.expect(..))`. A block comment containing the text is no longer flagged, which is fine. Single-line attributes at line start, indented ones, cfg_attr, `reason=`, `#![..]` and the cfg(test)-on-fn case are all still caught (probed, equal to old). Rustfmt normally puts statement attributes on their own line, so the exposure is small, but the script is a policy gate. Fix: after the line-start scan, also run the old whole-line regex as a second pass (any hit not already reported by the attribute scan is reported), or find `#[`/`#![` anywhere in a line and read from there.

### Minor 2: a pending step-1 pick is not cleared by re-picking the committed value
crates/refugium-view/src/wizard/machine.rs:530-536 and set_taproot (~:546). `select_preset` and `set_taproot` compare the new pick with the committed `self.preset`/`self.taproot` while `preset()`/`taproot()` now show the pending one. With a real A9 that prices a pick (pending set), the user then clicks the committed value: the early return leaves the pending change in place and the UI keeps showing the other pick. Picking a third value silently replaces the pending change (no `idle()` guard). The stand-in never produces a pending step-1 pick, so tests cannot see it. Fix: compare with the effective value (`self.preset()`/`self.taproot()`), and clear or refuse (`Pending`) when a change is already pending, as the other edit entry points do.

### Minor 3: the furthest-step rule keys off draft.reached, not the model's furthest
crates/refugium-view/src/fixtures/wizard.rs:911 `draft.reached.is_none_or(|r| step >= r)`. If an A9 answers `entered` with None (as RecordingA9 does) the draft's reach stays None while the model's furthest advances; an edit on an earlier step then counts as "furthest" and costs nothing. Not reachable with the shipped stand-in (entered sets reached, and plated drafts set reached), but the stand-in is the template for the real A9. Fix: document that A9 must set `reached` in `entered`, or pass the model's furthest to `change`.

### Nit 1: g13.yml and ci.yml both run on push and pull_request
The same overlap existed in ci.yml; with the split, a branch matching `ci/**` with a PR now starts g13 twice (distinct concurrency groups: ref vs PR number), and non-cancelling means both finish (about 20 min each on the one Linux runner). Consider limiting `push` to main/master or dropping the PR trigger on one of them.

### Nit 2: Windows step comment
ci.yml says CARGO_TARGET_DIR "is not set by this workflow" but the job-level env is not shown to be free of it; harmless, but a runner whose `.env` sets it relative resolves against the step's cwd (GetFullPath). Prefer asserting it is absolute.

## Owner proposals
The defaults taken (furthest-step edit costs nothing; step-1 picks routed through A9; Roman numeral left in REVISITING; rail shows no reason) have no correctness problem I could find. Minor 2 above is the only one the step-1 routing exposes.
