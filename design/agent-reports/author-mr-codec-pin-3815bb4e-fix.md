# Author report: FIX document for the rw mr-codec pin bump 32dab049 -> 3815bb4e

Document: `design/FIX_mr_codec_pin_3815bb4e.md` (branch fix/mr-codec-pin-3815bb4e, base ca7d9bd06a16de2970fa1f35398fc11d861e2b83). The branch carries the document and this report only; the bump and the row are not committed (they are the files `/scratch/cache/rw-pin-3815bb4e/bump.patch` and `red-row.diff`, both `git apply --check` clean on the base).

## Run results (each run as printed, worktree /scratch/cache/wt-rw-pin-3815bb4e)
- Bump: `nix develop .# -c cargo update -p mr-codec`: Removing ...32dab049, Adding ...3815bb4e, "Locking 1 package"; diff = Cargo.toml L43, L44, L46 and Cargo.lock L2934 only.
- RED (base + row): `FAIL [   0.038s] (1/1) refugium-view::create_round pin_3815bb4e_verify_line_glosses_seeds_you_hold`; `Summary [   0.039s] 1 test run: 0 passed, 1 failed, 124 skipped` (logs/row_red3.log). Reason: the old pin's checklist line lacks the SEEDS_YOU_HOLD gloss.
- GREEN (base + row + bump): `PASS [   0.038s] ... pin_3815bb4e_verify_line_glosses_seeds_you_hold`; `Summary [   0.038s] 1 test run: 1 passed, 124 skipped` (logs/row_green3.log).
- Plant (Cargo.toml bumped, lock not): `error: the lock file ... needs to be updated but --locked was passed`, exit 102.
- `cargo fmt --all --check` with the row applied: ok.
- Probe (deleted, not in the branch): the example's Minted stdout on both pins differs in exactly one line (190), the closing checklist's verify sentence. Items 1, 2, 3, 5, 6 and 4b of recon section 5 do not occur in it.
- Suite: not rerun (the recon's suite.log: 1084 of 1084, 341 of 341; one test is added). Tests that change: none.
- Greps of rw crates and specs for the old texts: no quote of an old text.
- Logs: /scratch/cache/rw-pin-3815bb4e/logs/. origin/main still ca7d9bd0.

## Open points (decided here only because the brief required text; reviewer to confirm or route)
1. The row's name `pin_3815bb4e_verify_line_glosses_seeds_you_hold` is mine (the brief names none).
2. The FOLLOWUPS entry's key `rw-changelog-stale-pin`, its Tier line and its Owning phase value (`rw mr-codec pin bump 3815bb4e`) are mine; the brief gave the kind (`deferred-minor`) and the heading form only.
3. The Cargo.toml comment on L43 reads `(PR 179)`; the brief said "mr PR 179" in the form that now names PR 163.
4. Items 1, 2, 3, 5, 6 and 4b are stated from the mr diff, not from an rw run: no existing rw helper reaches them (the example has no hot seat, no addendum, no shapes file). Item 4a is the one that reaches rw. The recon's item 5 was larger than it said: `current_command` also prints `--min-lead` as given (`36h` stays `36h`) and a ` --card` tail on a chain; both are in the document.
5. Item 6's two `--shapes` block 0 refusals are referenced by mr.diff line, not pasted in full.

No STOP.

Critical 0 / Important 0 / Minor 0 (open points above: 5)
