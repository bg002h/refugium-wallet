d23-minors-regrade: 150 items read; 0C/0I re-graded

# D23 deferred Minors and Nits, re-graded (Opus, medium)

**Brief.** Brian asked on 2026-10-20: "look at all d23 minors and see if any seem
important in retrospect". This audit asks one question of every open
`deferred-minor` item from lane D23: is it C or I now, given everything built
since it was filed?

**Base.** The worktree is off `origin/main` 0f5b15c. PR #35 (`build/d23-7`) is not
merged, so I read `FOLLOWUPS.md`, the plan, the code and `whole-diff-gui-d23-7.md`
at `origin/build/d23-7` fdead93. Rules are from `coordinator/RULES.md`: the
likelihood test, the advice lens, and secret handling is never C or I.

**Scope.**
- Included: `ui-spec-d23-r1` to `r11`, and `ui-spec-d24-r1`/`r2`. Draft 24 is the
  spec lane D23 builds.
- Included: `gui-plan-d23-r1` to `r3` and `gui-plan-d24-r1` to `r3`. These are the
  lane D23 plan, drafts 9 and 10.
- Included: the whole-diff entries for D23-0 to D23-7, `fix-d23-rulings` (#30),
  `fix-http-cap` (#27) and `fix-http-line` (#29).
- Included: the D23-3 r1 whole-diff Minors. They were never filed (see "Process
  notes").
- Excluded: `ci-trim` (#28), the CI skip PR (#33), every provisional STOP owed to
  Brian, and every item already closed by a bracket mark (done, built, confirmed,
  settled by draft 24 or decided by a STOP).
- Count: 95 items were closed by such marks. I read them and did not re-grade them.
  The 150 open items are all in the table below.

## Where I looked hardest (the brief's five patterns)

- **Combinations that give a wrong result.** Two pairs were checked against code.
  Neither gives a wrong card, address, amount or PSBT.
  - *Stale PSBT plus Balance re-show* (d23-7 M-2 with STOP 1 (b)/(c)):
    - `shown_result` keys on `WatchStamp` (run, epoch, generation).
    - Every field edit is refused while `building`, and every accepted edit calls
      `changed()`.
    - So a re-shown Review always pays the recipients and amounts now in the
      fields, from this Watching.
    - It can only be stale (inputs already spent), which the "same coins" line
      covers.
  - *r3 send M-3* (the change step runs with "Send everything") *plus the D23-6
    STOP 1 binding* (`api::address` refuses every untied seat at mr 922027fe):
    - On a "Checked, not every seat tied" setup, the change step's mr refusal
      blocks every Send, "Send everything" included, though "Send everything" needs
      no change address.
    - It fails closed with mr's own text, and an untied setup needs a card without
      fingerprints or with lost seat checks.
    - Still Minor. It belongs with the D23-6 M5 / STOP 1 holder-work item Brian
      ratifies.
  - *r9 M2* ("kept results exist" during a failed run). `BalanceModel::shown`
    shows amounts only for a read whose stamp equals the current Watching
    (`read_now(restore.watch_stamp(node))`). Already built correctly.
- **A broken "fails closed" premise.** I checked each fails-closed claim against
  code. None was broken.
  - d24-r1-cbs M-6: `walletcreatefundedpsbt` gets `add_inputs: false`
    (`send/build.rs:326`), so `inputs: []` cannot make Core pick coins from other
    members. Core refuses.
  - r3 send M-3: holds, as above.
  - d23-4 M-2: the lock is given back. A Check press clears the stale
    `checking`.
  - Session fact "scanned" is global (`watch.rs:176`), but E5 admits only the
    session's setup (spec E5, `restore/mod.rs:730`). A second setup cannot reuse
    another setup's "scanned" to skip item 5a.
- **Tests that cannot fail.** These were found:
  - `connect_timeout_is_10s` (d23-2 M-2 / plan-d23-r1 tests M-2);
  - the 6-second and +61-minute clauses (d23-5 M2, d23-6 M2);
  - the focus-loss half of `send_payto_checked_by_build_only` (d23-7 N-1);
  - half of `receive_open_rows_never` (plan-d23-r1 tests N-2);
  - one Catches cell of `regtest_balance_split` (d23-6 M1).

  In each case the code under the clause is correct, or another row (or D23-8)
  catches the mutant:
  - `http.rs:107` passes `self.connect_timeout`.
  - `balance_filter_and_split` kills the `mine.trusted` mutant.

  None is a gate whose whole claim is false, so none is C.
- **Backstops in later phases.** I checked each D23-8 row in the plan (L3836-3864):
  - d23-5 M2 and d23-6 M2: covered by `round_no_call_on_mock_time` (step 6
    Scanning, Balance with amounts, Receive at Address ready).
  - d23-6 M3: covered by `round_entry_points` (the Node screen from Balance,
    Receive and Send in Node not reachable).
  - **d23-1 M-4 has no backstop.** Its FOLLOWUPS owner is "D23-8 (per-screen
    checks)", but no D23-8 row asserts `MrPanel`'s amber failure lines, warning
    icon or per-line selectability. It stays Minor, because the texts still render
    and nothing is wrong. It needs an owner (see the table).
  - plan-d24-r2 tests M-4 is also open: D23-8's scan still lists the four
    patterns, not the widened set.
- **Holder work.**
  - d23-6 M5: adding seat checks after Watching costs Check plus "Watch this
    setup" only. Item 5b gives Watching with no rescan, because "scanned" holds and
    nothing is missing (`run.rs:359-363`; spec journey row "after 6 | adds seat
    checks").
  - d24-r2-nr M-2: a 503 "Work queue depth exceeded" from another busy RPC client
    is the one Minor that can cost hours. It goes to R4, then E18 clears "scanned",
    then item 5a rescans the whole chain. It needs a second heavy RPC client on the
    same signet Core at the moment of a call. Still Minor this round. Re-grade it
    before a mainnet round.
  - Neither discards anything the holder typed or saved.

## Table

Grades: old M/N, new M/N. "Fixed in code" means the current code already does what
the item asks, but the item has no closing mark.

| item id | phase | old | new | reason |
|---|---|---|---|---|
| ui-spec-d23-r1 create M-1 | D23-3 | M | M | §8.4 table word ("cited"); spec text only |
| ui-spec-d23-r1 create M-2 | D23-3 | M | M | Guided detection is built (`take_result` scans the top line for the four flags); spec text |
| ui-spec-d23-r1 create M-3 | D23-3 | M | M | sibling form decided by PMD-2, which draft 24 folded; spec text |
| ui-spec-d23-r1 create M-4 | D23-3 | M | M | Mint waits for Synced; fails closed (waits) |
| ui-spec-d23-r1 create M-5 | D23-3 | M | M | file-entropy wording; no build effect |
| ui-spec-d23-r1 create N-1 | D23-3 | N | N | example text |
| ui-spec-d23-r1 restore M1 | D23-6 | M | M | built as first in export order (`receive_descriptor`), cross-checked against mr's address (item 4) |
| ui-spec-d23-r1 restore M2 | D23-4 | M | M | legend lines; mr's text is shown verbatim |
| ui-spec-d23-r1 restore M3 | D23-5 | M | M | `-keypool` line is in export's panel |
| ui-spec-d23-r1 restore M6 | D23-6 | M | M | built as PMD-7b `NoMember00` state |
| ui-spec-d23-r1 send M-1 | D23-2 | M | M | Windows cookie order; a miss is U1 naming the path (fails closed) |
| ui-spec-d23-r1 send M-2 | D23-2 | M | M | `rpcauth` advice is moot: cookie-only round (U1 says so) |
| ui-spec-d23-r2 create M-1 | D23-3 | M | M | `-tr` presets offered; Send refuses taproot with its text (fails closed) |
| ui-spec-d23-r2 create M-2 | D23-3 | M | M | sibling-tick wording; mr still judges |
| ui-spec-d23-r2 create M-3 | D23-3 | M | M | legend lines; spec text |
| ui-spec-d23-r2 create N-1 | D23-3 | N | N | field name |
| ui-spec-d23-r2 restore M1 | D23-6 | M | M | Refugium locks nothing |
| ui-spec-d23-r2 restore M5 | D23-5 | M | M | catch-up scan has no text; no wrong amount (Balance reads only after Watching) |
| ui-spec-d23-r2 send M-1 | D23-7 | M | M | `fee` and `value` go through `balance::sats` (`send_review`); spec text |
| ui-spec-d23-r2 send M-2 | D23-7 | M | M | spec wording |
| ui-spec-d23-r2 send M-3 | D23-7 | M | M | no reply is R1-R4, so Node not reachable; draft 24's rows decide it |
| ui-spec-d23-r3 create M-1 | D23-3 | M | M | fingerprint-00000000 refusal shows mr's text; fails closed |
| ui-spec-d23-r3 create M-2 | D23-3 | M | M | PMD-7h label normalisation built (`create_step3_key_normalisation`) |
| ui-spec-d23-r3 create M-3 | D23-3 | M | M | legend lines |
| ui-spec-d23-r3 create N-1 | D23-3 | N | N | fixture vs `block_table()` |
| ui-spec-d23-r3 restore M1 | D23-4 | M | M | missing hint; mr's text shown |
| ui-spec-d23-r3 send M-3 | D23-7 | M | M | fails closed; combines with D23-6 STOP 1 to block "Send everything" on untied setups (see above); goes with D23-6 M5 to Brian |
| ui-spec-d23-r3 send N-1 | D23-7 | N | N | "receiving payments" wording on the change step |
| ui-spec-d23-r4 create M-1 | D23-3 | M | M | legend field name |
| ui-spec-d23-r4 create M-2 | D23-3 | M | M | secret-handling class (never C/I) |
| ui-spec-d23-r4 create M-3 | D23-3 | M | M | SLIP-132 pre-check order; reaches mr's checksum text (fails closed) |
| ui-spec-d23-r4 restore M1 | D23-4 | M | M | text names the wrong source of the plate lines |
| ui-spec-d23-r4 restore M2 | D23-4 | M | M | whitespace rule "each line" |
| ui-spec-d23-r5 create M-1 | D23-3 | M | M | PMD-7i built; D24-E3 settles the consents |
| ui-spec-d23-r5 create N-1 | D23-3 | N | N | when "Cleared" goes |
| ui-spec-d23-r5 restore M2 | D23-5 | M | M | spec text; build waits for item 7 and the cookie read (`watch_item7_cookie_after_last_reply`) |
| ui-spec-d23-r5 restore M3 | D23-2 | M | M | draft 24 gives 503 U3/R4; fails closed |
| ui-spec-d23-r6 send M-2 | D23-7 | M | M | Core's advice names controls Refugium lacks; Not built (fails closed) |
| ui-spec-d23-r8 restore M2 | D23-6 | M | M | built: kept results' export, cleared by any input change (`kept_at` generation filter) |
| ui-spec-d23-r9 restore M1 | D23-6 | M | M | built: Receive uses `restore.kept` |
| ui-spec-d23-r9 restore M2 | D23-6 | M | M | built: amounts only under the current Watching stamp |
| ui-spec-d23-r9 restore M3 | D23-6 | M | M | no Rescan button in draft 24; item 3/4 texts during a run |
| ui-spec-d23-r10 restore N1 | D23-5 | N | N | fold-record text |
| gui-plan-d23-r1 build M1 | D23-1 | M | M | fixed in code: `arboard … default-features = false`; `Cargo.lock` has no `fax`/`tiff` |
| gui-plan-d23-r1 build M2 | D23 close | M | M | `deny.sh` `MAX_AGE_DAYS=30` on a 2026-10-03 pin turns `policy` red on 2026-11-02 with a clear "bump ADVISORY_DB_REV" message; no D23-8 commit names the bump. Time-bound: if D23 is not closed by then, the bump becomes a blocking red gate |
| gui-plan-d23-r1 build M3 | D23-2 | M | M | Core pin and regtest preamble; CI job exists |
| gui-plan-d23-r1 build M4 | D23-0 | M | M | process (draft PR per phase) |
| gui-plan-d23-r1 build M5 | D23-1 | M | M | clipboard seam built (D23-6 `round_fields::install`) |
| gui-plan-d23-r1 build N1 | D23 close | N | N | r3 entry has no `Status:` line (still true) |
| gui-plan-d23-r1 build N2 | D23 close | N | N | closed items carry bracket marks only |
| gui-plan-d23-r1 tests M-1 | D23-8 | M | M | secret-handling class; per-screen rows exist (node, restore, send) |
| gui-plan-d23-r1 tests M-2 | D23-2 | M | M | test cannot see the value used, but `http.rs:107` uses `self.connect_timeout` |
| gui-plan-d23-r1 tests M-9 | D23-0 | M | M | closed in effect by D23-1 `mr_call_uses_stack_bytes` |
| gui-plan-d23-r1 tests N-1 | D23-0 | N | N | section reference |
| gui-plan-d23-r1 tests N-2 | D23-6 | N | N | `receive_open_rows_never` half vacuous; the row kills another mutant (d23-6 report) |
| gui-plan-d23-r2 tests M-4 | D23-2 | M | M | classification cases missing; the code paths go to the same fail-closed states |
| gui-plan-d23-r2 build M-1 | D23-2 | M | M | fixed in code: own datadir and `free_port()` (`regtest_support/mod.rs:31`, `regtest_node.rs:28`) |
| gui-plan-d23-r2 build M-2 | D23-2 | M | M | fixed in code: feature clippy in `ci.yml:298` |
| gui-plan-d23-r2 build M-3 | D23-2 | M | M | features named in `scripts/regtest.sh` |
| gui-plan-d23-r2 build M-4 | D23-2 | M | M | row wording |
| gui-plan-d23-r2 tests N-1 | D23-3 | N | N | negative text rules unpinned; built |
| gui-plan-d23-r3 build M-1 | D23-2 | M | M | `cargo tree` excludes dev-deps; a release-graph leak is still caught |
| gui-plan-d23-r3 build M-2 | D23-8 | M | M | D23-8 "Commits: RED; GREEN; walk report": no shape for a walk-driven change; process |
| gui-plan-d23-r3 tests M-7 | D23-5 | M | M | "rename or unload" advice (as d24-r1-nr M-3) |
| gui-plan-d23-r3 tests M-8 | D23-2 | M | M | 503 with JSON-RPC body: no row; fails closed |
| gui-plan-d23-r3 tests M-12 | D23-1 | M | M | secret-handling class |
| gui-plan-d24-r1 tests M-3 | D23-2 | M | M | no row for the connect timeout passing; code uses it |
| gui-plan-d24-r1 tests N-1 | D23-2 | N | N | scan patterns (as plan-d24-r2 M-4) |
| gui-plan-d24-r1 build M-4 | D23-2 | M | M | fixed in tests: mr-gui fixtures set `"time": now()` from `SystemClock` (`balance_behaviour.rs:45`, `create_round_behaviour.rs:44`) |
| gui-plan-d24-r1 build N-1 | D23-2 | N | N | harmless U1 at binary launch |
| gui-plan-d24-r2 tests M-2 | D23-3 | M | M | code-2 "nothing was saved" under a saved card; spec text, harmless |
| gui-plan-d24-r2 tests M-4 | D23-8, D23-2 | M | M | D23-8's scan still has the four patterns (plan L3854); no plausible build form evades it |
| gui-plan-d24-r3 N-1 | D23-8 | N | N | 61-minute horizon |
| ui-spec-d24-r1-nr M-1 | D23-2 | M | M | U5 "Press Retry" when Retry cannot help; needs two Cores or a crash-left cookie plus a mismatched port; fails closed |
| ui-spec-d24-r1-nr M-2 | D23-2 | M | M | U1 "writes it when it starts" for a permission failure; text names the path (`reply.rs:48`); fails closed |
| ui-spec-d24-r1-nr M-3 | D23-5 | M | M | advice names no next step; fails closed |
| ui-spec-d24-r1-nr M-4 | D23-5 | M | M | v1 text contradiction; no percentage built |
| ui-spec-d24-r1-nr M-5 | D23-5 | M | M | built as the item asks; spec text |
| ui-spec-d24-r1-nr M-6 | D23-2 | M | M | U6 text for an unload by another client |
| ui-spec-d24-r1-nr M-7 | D23-5 | M | M | no close warning; next session rescans (5a) |
| ui-spec-d24-r1-nr M-8 | D23-5 | M | M | `Instant` under-reports across suspend; display only |
| ui-spec-d24-r1-nr N-1 | D23-2 | N | N | section cite |
| ui-spec-d24-r1-nr N-2 | D23-2 | N | N | momentary check 6; Retry/job button fixes |
| ui-spec-d24-r1-cbs M-1 | D23-7 | M | M | From shows no read time; Build re-reads with `listunspent` |
| ui-spec-d24-r1-cbs M-2 | D23-6 | M | M | read line has no date; block number shown |
| ui-spec-d24-r1-cbs M-3 | D23-3 | M | M | built (`fold_r1_i3_path_line_once_synced`); spec text |
| ui-spec-d24-r1-cbs M-6 | D23-7 | M | M | `add_inputs: false` (`build.rs:326`), so Core refuses `inputs: []`; fails closed, premise verified |
| ui-spec-d24-r1-cbs M-7 | D23-7 | M | M | built (`send_payto_trim`); spec text |
| ui-spec-d24-r1-cbs M-9 | D23-7 | M | M | false greyed text on open-row members; Receive never hands out open rows, so funds there need an outside payer |
| ui-spec-d24-r1-cbs N-1 | D23-6 | N | N | built as "only while Balance shows amounts" |
| ui-spec-d24-r1-cbs N-2 | D23-6 | N | N | built; spec text |
| ui-spec-d24-r1-cbs N-3 | D23-6 | N | N | built with a minus sign; spec text |
| ui-spec-d24-r2-nr M-2 | D23-2 | M | M | work-queue 503 leads to a full rescan (hours); needs a heavy second RPC client; signet round; re-grade before mainnet |
| ui-spec-d24-r2-nr M-3 | D23-2 | M | M | status bar "Synced" beside a tip text |
| ui-spec-d24-r2-nr M-4 | D23-2 | M | M | session tip; path line does not depend on it |
| ui-spec-d24-r2-nr M-5 | D23-6 | M | M | built (`ReceiveState::ReadFailed`); spec text |
| ui-spec-d24-r2-nr M-6 | D23-6 | M | M | as cbs M-2 |
| ui-spec-d24-r2-nr N-1 | D23-2 | N | N | blank challenge line implied |
| gui-d23-0 N-1 | ownerless | N | N | stale `create.rs` existence assert |
| gui-d23-1 M-2 | ownerless | M | M | secret-handling class |
| gui-d23-1 M-3 | ownerless | M | M | secret-handling class |
| gui-d23-1 M-4 | D23-8 | M | M | **backstop missing:** no D23-8 row asserts `MrPanel`'s amber lines, icon or selectability; texts still render. Re-own: add a case to a D23-8 row, or make it ownerless |
| gui-d23-1 N-1 | ownerless | N | N | test window in binary |
| gui-d23-1 N-2 | ownerless | N | N | `--keys-file` unreachable |
| gui-d23-2 M-2 | ownerless | M | M | as plan-d23-r1 tests M-2 |
| gui-d23-2 M-4 | ownerless | M | M | "Core 21.1" for 0.21.1; state right, fails closed |
| gui-d23-2 M-5 | owed-to-brian | M | M | 503 text differs; both outcomes fail closed |
| gui-d23-2 N-1 | ownerless | N | N | Not connected without Retry |
| gui-d23-2 N-2 | ownerless | N | N | empty path in U1 after a cleared field |
| gui-d23-2 N-3 | ownerless | N | N | row wording |
| fix-http-cap N-1 | ownerless | N | N | class inconsistency; both fail closed |
| fix-http-line N-1 | ownerless | N | N | row name |
| fix-http-line N-2 | ownerless | N | N | UTF-8 cut is NoReply; fails closed |
| gui-d23-3-r2 M-1 | ownerless | M | M | untested `paths_running` decrement; code correct |
| gui-d23-3-r2 M-2 | ownerless | M | M | path line can wait until Continue; three timing conditions; nothing wrong shown |
| gui-d23-3 r1 M-1 (unfiled) | none | M | M | still in code: `changed()` (`create/mod.rs:436`) clears neither `shown` nor `job_text`; mr judges every Mint |
| gui-d23-3 r1 M-2 (unfiled) | none | M | M | `step2_complete` with no rows; fails closed |
| gui-d23-3 r1 M-3 (unfiled) | none | M | M | untick not refused at the bridge during a Mint; generation check drops the result |
| gui-d23-3 r1 N-1 (unfiled) | none | N | N | `#[doc(hidden)]` presets |
| gui-d23-3 r1 N-2 (unfiled) | none | N | N | `CFLAGS` shadowing |
| fix-d23-rulings M-1 | owed-to-brian | M | M | "Tick the consent again" unfollowable in Guided; Save disabled; Advanced plus switch after Mint |
| fix-d23-rulings M-2 | ownerless | M | M | D24-E3 text omits two ratified choices |
| fix-d23-rulings M-3 | ownerless | M | M | closure should cite f46ba30 |
| fix-d23-rulings M-4 | ownerless | M | M | two paths without a row |
| fix-d23-rulings N-1 | ownerless | N | N | doc comment |
| fix-d23-rulings N-2 | ownerless | N | N | dead code |
| fix-d23-rulings N-3 | ownerless | N | N | singular wording |
| gui-d23-4 M-1 | ownerless | M | M | no Plate entry at open; one extra press; fails closed |
| gui-d23-4 M-2 | ownerless | M | M | spawn failure leaves `checking` true; the lock is given back (`restore_round.rs:297-302`) and the next Check press clears it |
| gui-d23-4 M-3 | ownerless | M | M | bindings exist (`restore_round.rs:560,574,593`; `restore.slint:252-280`); only untested |
| gui-d23-4 N-1 | ownerless | N | N | unreachable at 922027fe |
| gui-d23-4 N-2 | ownerless | N | N | row wording |
| gui-d23-4 N-3 | ownerless | N | N | unreachable on signet |
| gui-d23-5 M1 | ownerless | M | M | Core always sends `success` |
| gui-d23-5 M2 | ownerless | M | M | backstop exists: D23-8 `round_no_call_on_mock_time` (step 6 Scanning) |
| gui-d23-5 N1 | ownerless | N | N | gate true for a hidden button |
| gui-d23-5 N2 | ownerless | N | N | no button at Wallet unusable |
| gui-d23-6 M1 | ownerless | M | M | Catches cell false; `balance_filter_and_split` kills the mutant |
| gui-d23-6 M2 | ownerless | M | M | backstop exists: D23-8 `round_no_call_on_mock_time` |
| gui-d23-6 M3 | ownerless | M | M | "Press Retry" with no Retry on Balance/Receive; D23-8 `round_entry_points` builds the Node screen route |
| gui-d23-6 M4 | ownerless | M | M | blank Receive after a lock clash; Refresh enabled; fails closed |
| gui-d23-6 M5 | owed-to-brian | M | M | re-watch after adding seat checks is 5b (no rescan); about 2 presses plus mr time |
| gui-d23-6 N1 | ownerless | N | N | text twice |
| gui-d23-6 N2 | ownerless | N | N | `chrono` edge |
| gui-d23-7 M-1 | ownerless | M | M | boundary mutant untested; code is `sum < a` (`build.rs:318`), correct |
| gui-d23-7 M-2 | owed-to-brian | M | M | stale, never wrong (verified: fields locked while building; stamp-keyed) |
| gui-d23-7 M-3 | owed-to-brian | M | M | outcome fail-closed; classification only |
| gui-d23-7 N-1 | ownerless | N | N | no focus-loss callback exists |
| gui-d23-7 N-2 | ownerless | N | N | unreachable while Watching |
| gui-d23-7 N-3 | ownerless | N | N | commit placement |

## Re-graded C or I

None.

## Process notes (not grades)

1. **The D23-3 whole-diff r1 Minors and Nits were never filed.**
   - The report: `whole-diff-gui-d23-3.md` (M-1 to M-3, N-1, N-2).
   - The fold record that says they are "not folded here": `gui-d23-3-r1-fold.md`
     L6.
   - `FOLLOWUPS.md` has no entry for them, on main or on `build/d23-7`.
   - They are graded above. They need a `gui-d23-3-whole-diff-deferred-minors`
     entry.
2. **Items whose fix is already in code but which carry no closing mark:**
   - plan-d23-r1 build M1;
   - plan-d23-r2 build M-1 and M-2;
   - plan-d24-r1 build M-4.
3. **A time-bound item.** plan-d23-r1 build M2 (the `deny.sh` pin goes stale
   2026-11-02, 13 days out). If D23-8 or any later PR runs CI after that date
   without the bump, the `policy` job goes red.
4. **No backstop.** gui-d23-1 M-4 names D23-8 as owner, but no D23-8 row covers it.

## What I ran

- Read-only inspection. I made no build and ran no mutant: no item needed one to
  settle it, and the two reviewer mutants I rely on (d23-7 M-1, d23-6 M1) are
  recorded in their reports.
- `CARGO_TARGET_DIR` was not created.
- I used a second detached worktree at `origin/build/d23-7`,
  `/scratch/code/shibboleth/rw-d23-minors-audit-d237`, and removed it at the end.
