# Combined review r2: refugium-wallet #57, the r1 fold only

Reviewer: Opus, medium effort, 2026-10-25. Scope `git diff 40da0c8..482250d` (fold 4ac5476
plus its record). Brief `coordinator/briefs/combined-spec-r2.md`. Detached worktree
`/scratch/code/shibboleth/rw-spec-combined-r2` at 482250d.

**Counts: 0 C / 0 I / 1 M / 1 N.** Fold accounting: both findings come from 4ac5476
(authored Opus, medium).

Machine checks at 482250d: `spec-d24-e35-check.py --followups design/FOLLOWUPS.md` rc=0;
`spec-d24-e31-check.py --followups design/FOLLOWUPS.md` "PASS: 0 failed". Mutations (each
run once, then reverted): item 6's `assert_eq!(s3, s1, ...)` changed to `s2` -> e31 2 FAIL;
"when neither is given it exits 1" back to "else it exits 1" -> e31 2 FAIL; `--test-threads 1`
re-added to item 6 -> e31 2 FAIL; FOLLOWUPS P-28 back to `(owed-to-brian)` -> e35 1 FAIL;
M-1's parenthesis removed -> e35 0 FAIL; item 8's `cargo update -p mr-codec` back to
`cargo vendor --locked vendor/` -> e35 0 FAIL; spec header back to "P-25 to P-28" -> e35 0
FAIL (see N-1).

Commands run as printed (I-1, run what you print):
`gh pr view 108 -R bg002h/mnemonic-refugium --json mergeCommit` ->
`{"mergeCommit":{"oid":"eddde265af1b68d3d1e3b463c0ce004537af01d1"}}` (state MERGED);
`git merge-base --is-ancestor eddde265af1b68d3d1e3b463c0ce004537af01d1 origin/master` in
mnemonic-refugium -> 0. `git diff --stat 922027fe eddde265 -- crates/ Cargo.toml Cargo.lock`
-> only `crates/mr-codec/src/tip.rs` and `tests/m9_tip.rs`, so mnemonic-refugium's
workspace `Cargo.toml`/`Cargo.lock` and the repeated `[patch]` do not move and "only
mr-codec's `source` line changes" holds. eddde265 `tip.rs` L238 ends "more than 180 days".
No refugium-wallet test quotes "more than 180" (only the e35 check script's refusal).

## Minor

- M-1 [4ac5476, Opus medium] Item 8 "and the comments that name 922027fe to that commit"
  does not bound which comments. Outside `Cargo.toml` (L44, L47), refugium-wallet has
  provenance comments naming 922027fe: `ci/regtest/get-core.sh` L4 ("Copied from
  mnemonic-refugium 922027fe"), `crates/refugium-node/src/checks.rs` L17 (`export.rs:1181`
  at 922027fe), and four test docs "mr 922027fe gives 34" (`balance_behaviour.rs` L36,
  `restore_behaviour.rs` L271, `round_screens.rs` L55, `send_behaviour.rs` L36). A literal
  builder retargets them all to a commit nobody re-checked them against (true today, as
  922027fe..eddde265 touches only `tip.rs`, but a claim not checked). Nothing fails and no
  result is wrong. Fix: "and the two comments in `Cargo.toml` (L44 and L47) that name
  922027fe".

## Nit

- N-1 [4ac5476] The e35 check pins P-28's ratification only in FOLLOWUPS: it does not
  pin the spec header's "P-25 to P-27; P-28 is ratified", §4.1.1's "ratified 2026-10-25",
  M-1's parenthesis or item 8's no-vendoring text (each reverted alone still passes). The
  fold record's "`spec-d24-e35-check.py` expects P-28 ratified" holds for FOLLOWUPS only.

## Checked, no finding

- I-1: item 8 and FOLLOWUPS item 8 name no sha; the pin is #108's master merge commit,
  resolved at build time with the printed `gh` command (which works and gives the merge
  commit, not the branch commit a33c4ddf); the build STOPs if #108 is unmerged; `cargo
  update -p mr-codec`; no vendoring in either text. The finding is closed.
- M-1 (r1): §4.1.1 now excludes the test-chain line; it agrees with the prefix list.
- M-2: the spec's item 6 neither names a screen nor states a stop count, and its
  assertions (`s1 != s2`, `s3 == s1`, `s4 == s2`) are what the coordinator's plan addition
  ("name the screen (Start) and first assert it has at least 3 focus stops") needs: with
  3 or more stops a forward Tab from `s2` cannot reach `s1`, so "a platform report that
  gives Shift up before Tab" fails `s3 == s1`; with 2 stops and wrap it would not. "opens
  `AppWindow` ... with `shell::install` as that row does" binds the window setup, not 3f9f9a6's
  walk to Minted, so the plan can name Start without contradicting it. `focused(&app)` exists
  at 3f9f9a6 (`w38_xvfb.rs` L62) and returns `<n rings>` for not exactly one ring, which the
  "does not begin with `<`" assertion catches. The `resync_record()` assertion is "holds",
  so the two earlier plain Tabs do not break it.
- N-1, N-2 (r1): closed as written; FOLLOWUPS item 6 matches.
- P-28: spec header, part (c), §4.1.1 and FOLLOWUPS (entry line and status line) all say
  ratified 2026-10-25 with Brian's words; no "PROVISIONAL ... P-28" remains in the spec.
- Outside the items: the diff touches only these items, the two check scripts' pins for
  them and the e31 docstring line; nothing else changed.
