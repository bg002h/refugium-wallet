# GUI D23-7 build report: Send, one unsigned PSBT

Implementer: Opus, one implementer (plan lane D23, "Implementer protocol").
Branch `build/d23-7` off `origin/main` 0f5b15c (PR #34 merge), worktree
`/scratch/code/shibboleth/rw-build-d23-7`, target dir
`/scratch/code/shibboleth/rw-build-d23-7-target`. Draft PR #35 (no `.github/`
change; no golden changed).

## Outcome

All 33 planned rows are written by their exact names: 30 default rows and 3
regtest rows. Each failed at RED (it did not compile) and passes at GREEN. I
added 2 rows. There are 2 STOPs, both built provisionally with option A.
Every gate job is green locally on f0643b2, the code head.

In the mutation pass, 22 wrong implementations ran against the default rows
and 2 against the regtest rows. Each made its row fail. One of them survived
at first, and it is killed now that `send_not_built` has one more assertion
(below).

Pin check: mnemonic-refugium `origin/master` is 922027fe, the plan's pin.

## Rows: planned vs written vs added

| File | Planned | Written | RED | GREEN |
|---|---|---|---|---|
| `crates/refugium-view/tests/send.rs` | 30 | 30 (+1 added) | does not compile | pass |
| `crates/refugium-view/tests/regtest_send.rs` | 3 | 3 | does not compile | pass (Core 31.1) |
| `crates/mr-gui/tests/send_behaviour.rs` | 0 | 1 added | n/a | pass |

- Planned 33, written 33, added 2:
  - `send_screen_builds_and_saves` drives the Send screen through to a saved PSBT.
  - `send_fields_take_seed_rule` covers FOLLOWUPS gui-plan-d24-r1 tests M-9.
- No row passed at RED. The shared fixtures are in `tests/send_support/mod.rs`.
- `routes_round_trip` got `Route::Send` in its own commit (683ad7d), between RED and GREEN. The plan puts that in the RED commit, and I missed it there.

I fixed RED test code in GREEN. No assertion's meaning changed:
- The "calls after" helper counted only positional calls, but `walletcreatefundedpsbt` is a named call.
- `send_change_address` (a) now reads Build's tip at 324,701. The fixture's session tip is the Check's 324,700, not 100, so the row's mutant needs a different height.
- I removed a tab from `send_payto_trim`. PMD-7s trims only spaces and line breaks.

After the mutation pass, `send_not_built` also asserts that the fields are editable again, which is §12.3's own text (ba331b4).

## STOPs

1. `design/agent-reports/gui-d23-7-stop-1.md` (the spec is silent; this is FOLLOWUPS d24 M-8). Which events drop a PSBT not yet saved, beyond a field change and row E18?
   - Provisional option A: a Build's result shows only while the Watching it was built under stands.
   - So E1, E8, E25 and a new run drop it.
   - Balance's items 6 and 7 hide it, and it shows again after a good Refresh.
   - A later Build's result replaces it.
2. `design/agent-reports/gui-d23-7-stop-2.md` (the spec is silent). What form do the Review's lines take?
   - Provisional option A: `<address>: <amount> sBTC`, with ` (Change, back to this setup)` on the change output.
   - Then `Fee: <amount> sBTC` and `Inputs: <n>, <sum> sBTC`.
   - Then the fee warning, and the "Not signed" text last.

## What GREEN built

- refugium-view `send`:
  - `SendModel`. Send is enabled only while Balance shows amounts; otherwise it is disabled with Balance's text, amber and elapsed lines.
  - From comes from Balance's latest read. A `tr(` member is greyed with the taproot text, and that check comes first (PMD-7g). A member with no ` any time` part is greyed with its own text.
  - Pay to, Amount, Fee rate and "Send everything" each go through the seed guard.
  - Build's gate shows the running job's line first.
  - The Build job, `run_build`, calls in the spec's order: `getblockchaininfo`, `validateaddress`, then `getaddressinfo` on N, then the change step, then `listunspent [1]`, then `walletcreatefundedpsbt` with named arguments, then `decodepsbt`.
  - The change step runs Receive's items 1 to 4 on member (0, 0)'s change chain at Build's tip. PMD-7b's "No member (0, 0)" stops it.
  - Also: the sum check, Review, Save of the base64-decoded bytes, and `parse_amount`, `parse_fee`, `amount_string`, `fee_string`, with no `f64` anywhere.
- refugium-view `balance` keeps its latest read's per-member counts for From. There is also a new `Route::Send`.
- mr-gui:
  - `ui/round/send.slint` (`SendBridge`, `SendScreen`), with Send wired in `balance_round.rs`.
  - Balance's Send button, disabled with Balance's text.
  - The Build runs on an mr worker thread with `STACK_BYTES` of stack.
  - Save uses PMD-4's in-app dialog with D23-3 STOP 7's words. `TickBox` and `Modal` are now exported from `create.slint`.
- refugium-view depends on `base64` 0.23.1, the version already in `Cargo.lock`. The lock gains one dependency line and no package.
- `scripts/regtest.sh`: `EXPECT_310100=13`. The 26.0 count stays at 2.

## Readings taken (for the reviewer; not STOPs)

1. Pay to's refusal ("does not accept") and the own-address warning both stay until Pay to changes.
2. Amount's sum-check refusal stays until From, Amount or "Send everything" changes, or until the next Build starts.
3. A field change also removes the latest Build's error text, along with the Review.
4. Amount and Fee rate trim only spaces (" "), as the field table says. A tab or line break is refused.
5. A member whose receive descriptor starts with neither `wsh(` nor `tr(`, but has an any-time part, is greyed with no text. mr makes no such member.
6. If no change descriptor follows R, the result is "No member (0, 0)". mr always exports one.
7. Review's input count and sum come from `decodepsbt`'s `inputs[].witness_utxo.amount`.
8. Save stays possible while a later Build runs, because the Review stays during that Build (JS-12 (a)).
9. With "Send everything", the change step still runs, as written (r3 send M-3 is still deferred).

## FOLLOWUPS reconciliation (owning phase D23-7)

I annotated 26 lines in `design/FOLLOWUPS.md` (f0643b2):

- **Done with their rows:**
  - r1 send M-3 and r6 send M-3: `getaddressinfo` on N.
  - r2 send N-1: PMD-7g.
  - r4 send M-2 (`u64`), M-4 (trim) and N-1 (whole part 0).
  - r5 send M-2: the fields after R10; whether the Review stays is STOP 1 (c).
  - Plan review tests:
    - d23-r1 M-3: fee boundaries.
    - d23-r2 M-3 and M-9: the change step's PMD-7b case; home dir and Go back.
    - d23-r3 M-9 and M-10: surrounding spaces; the exhaustive `AddressRequest`.
    - d24-r1 M-7: the elapsed-time lines.
    - d24-r1 M-9: the Send part, as an added row.
    - d24-r3 M-1: each case starts with Send enabled and From chosen.
    - d23-r2 M-7: `fee` and `value` read through `sats`.
- **STOP:** d24 M-8 is STOP 1.
- **Built as written, still deferred** (spec text frozen at draft 24):
  - r2 send M-2 (wording)
  - r3 send M-3 and N-1
  - r6 send M-2 (advice)
  - d24 M-1 (no read time)
  - d24 M-6 (`inputs` [] gets Not built)
  - d24 M-7 (built per PMD-7s; spec text still to add)
  - d24 M-9 (open row)
- **Not this phase's:** gui-d23-6-whole-diff M5 (the coordinator's ratification batch).

## Gate (phase close)

Local, on f0643b2. Each job ran once, logs in
`/scratch/code/shibboleth/rw-d23-7-logs/gate/`:

```
fmt exit=0
nextest exit=0          Summary [ 23.777s] 484 tests run: 484 passed, 4 skipped
doc exit=0
clippy exit=0
clippy-win exit=0       (x86_64-pc-windows-gnu)
deny exit=0             advisories ok, bans ok, sources ok; self-test passed
codec exit=0
codec-self exit=0
unwrap exit=0           unwrap-deny: the unplanted tree, generated Slint module included, passes
xvfb exit=0             Summary [ 6.951s] 4 tests run: 4 passed, 0 skipped
regtest31 exit=0        regtest: Core 310100: 13 of 13 rows passed
regtest26 exit=0        regtest: Core 260000: 2 of 2 rows passed
regtest-clippy exit=0
tree exit=0             (release graph enables no test-regtest)
toml exit=0             (no Cargo.toml enables test-regtest)
rows exit=0             Starting 30 tests across 1 binary (1 test and 46 binaries skipped)
                        Summary [ 0.249s] 30 tests run: 30 passed, 1 skipped
added-rows exit=0       Summary [ 1.078s] 2 tests run: 2 passed, 30 skipped
```

`python3 scripts/plan-d23-coverage.py design/IMPLEMENTATION_PLAN_mr_gui_v1.md
--filters D23-7` prints "default 30" and "regtest 3". nextest started 30, the
planned count. regtest.sh's own count check passed: on 31.1, 13 = 10 earlier
+ 3 new; on 26.0, 2, unchanged. The windows and g13 jobs are CI-only, and I
did not wait for PR CI (Brian 2026-10-20).

Mutation pass (`/scratch/code/shibboleth/rw-d23-7-logs/mut/`, `mut.py`, in a
detached worktree). I ran 22 default-row mutants plus 2 regtest mutants, and
all are killed:

| Row | Wrong implementation |
|---|---|
| `send_disabled_states` | Send gated on the node state only |
| `send_payto_invalid` | Build goes on after `isvalid` false |
| `send_fee_field` | the fee rate read through `f64` |
| `send_everything`, `send_call_arguments` | inputs from the receive descriptor alone |
| `send_build_enabled` | Build enabled while another job runs |
| `send_build_order` | a second tip read; no tip read |
| `send_fields_after_error` | Build left disabled after R14 |
| `send_build_sum_changed` | no sum check |
| `send_change_address` | a stale tip |
| `send_not_built` | Build disabled after Not built; fields left read-only |
| `send_node_not_reachable_drops_unsaved` | E18 keeps the PSBT; the Review dropped at a Build's start |
| `send_from_list` | Balance counting the receive chain alone |
| `send_payto_trim` | no trim |
| `send_review_fee_warning` | the warning at exactly a tenth |
| `send_change_drops_psbt` | a field change keeps the PSBT |
| `send_save_binary` | base64 written; no replace question |
| `send_amount_field` | the amount read through `f64` |
| `send_from_both_failing` | the any-time text first |
| `send_payto_getaddressinfo_on_n` | `getaddressinfo` on the node |
| `regtest_send_everything_no_change` | no `subtractFeeFromOutputs`: Core 31.1 refuses with Not built |
| `regtest_send_psbt_member_inputs_only` | inputs from the receive descriptor alone |

The "fields left read-only after Not built" mutant survived until
`send_not_built` gained its editable-fields assertion.

On Core 31.1, `regtest_amount_strings_accepted` confirms every §12.3
"Amounts" string. `"0.00150000"` builds at `"1.5"`, `"1.234"`, `"1.500"` and
`"1000.000"`. "Invalid amount" comes back for the number
`0.30000000000000004`, for `"0.001500001"` and `"00.00150000"`, and for the
fee rates `"1.2345"`, `"007"`, `"1,5"` and `" 1.5"`.

## Measurement points

- **Commits** (`git log 0f5b15c..`), 8 before this report:

  | Commit | What |
  |---|---|
  | 9c88282 | RED |
  | 683ad7d | routes_round_trip |
  | 4d17f8e | GREEN |
  | f51b915 | added GUI row |
  | 0a0c21e, 112b777 | the 2 STOP files |
  | ba331b4 | mutation assertion, added row, gate fix |
  | f0643b2 | FOLLOWUPS |
  | this report | 1 more commit |

  There is no re-bless commit.
- **RED rows:** planned 33, written 33, added 2.
- **STOPs:** 2, both "spec silent". Rulings are pending.
- **Gate failures before the first green gate, by job:**
  - regtest-clippy: 1, in the first phase-close run (an unused import in `regtest_send.rs`). Every other job passed on that run.
  - clippy: 1, before commit (`wrong_self_convention`).
  - rows: 1, on the first GREEN run (3 rows failed: 2 from RED-helper defects, 1 from the session tip's fixture value).
  - mutation: 1 survivor (M10), now killed.
- **Size** (`git diff --stat 0f5b15c..f0643b2`): 26 files changed, 4712 insertions(+), 50 deletions(-). Outside `design/`: 23 files, +4575 / -24. No PNG.
- **Tests added:** 35 (30 default, 3 regtest, 2 added rows).
- **Wall-clock:**

  | Step | Time (2026-10-20, -0700) |
  |---|---|
  | branch | 15:59 |
  | RED | 16:11 |
  | GREEN | 16:24 |
  | local gate green | 16:34 |
  | draft PR #35 | 16:35 |
  | merge | pending |
