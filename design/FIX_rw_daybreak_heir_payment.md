# FIX: the heir's GUI payment and the mature drill mode (rw-7: RW-02, RW-03)

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-14. Track: small-fix, with an Opus FIX review (funds path).
Base: rw origin/main e20d6b2d57dbcc6f9cc89913d6687bdf702f89d0. Every line number below is on that base.
Sources (binding, used verbatim where they give text):
- coordinator `agent-reports/grade-daybreak-rw-1214.md`: "RW-02 ruling" (R2a-R2d), "RW-03 / drill design" (R3a), PR plan
  rows 11 (rw-7) and 12 (R-FG).
- coordinator `agent-reports/architect-rw-drill-oq-1214.md`: OQ-1 (where the mature mode runs), OQ-2 (GUI_HEIGHT 33,000),
  F1 (the signet heir stage), M1 (`-checkblockindex=0`).
- Brian 2026-12-14 on BRIAN-1: option (a) (scope below).
- Astra's current layer `rw-current.patch` (sha256 4045bb3d...2bb9), RW-02/RW-03 hunks only, changed as below.

## 0. Rulings (coordinator, 2026-12-14; not reopened)

- Q1: "Refugium Wallet cannot sign or broadcast in this version." (Brian's 2026-11-16 holder words), and the same
  one-word fix to the spec sentence at SPEC_ui_refugium_wallet.md:6310-6313 ("Refugium cannot sign" ->
  "Refugium Wallet cannot sign") in this PR.
- Q2: block heights in holder text use thousands separators ("block 33,000"), as the Send fallback lines do.

## 1. Scope

In: GUI Send sets nLockTime to the reached `after()` height for an owner-heir wallet (D9: the heir restores with the GUI and
a signing device only); the Review's "Not signed" text and fee line for that case; the spec (R2a); the mature regtest drill
mode `--visible-wallet-mature` (R3a), run nightly inside fresh-recovery's wallet surface (OQ-1) at GUI_HEIGHT 33,000
(OQ-2); the signet mode's heir stage (F1); the journey node's block-index audit (M1).

Out:
- **Taproot (Brian 2026-12-14, BRIAN-1 option (a)).** The heir payment is NOT extended to `tr(` members. GUI Send keeps
  refusing every -tr member (MD23-17, SPEC :6197, :6327) and the -tr From text ("This version cannot build a PSBT for a
  taproot refuge: ...") stays as it is. `reached_height` returns 0 for anything that is not exactly
  `wsh(or_d(pk(O),and_v(v:pkh(H),after(h))))`, so a -tr member could not reach it even if From listed one. GUI taproot
  Send is its own later phase (FOLLOWUPS line F-1 below).
- Other `after()`/`older()` paths of other presets (2of3-heir, 3of5-2heirs, custom): stay locktime 0 (FOLLOWUPS F-2).
- Sweeps and the move-in (`sweep`, `fund_set`) and the action flow (SP-11) pass lock height 0: their bytes and texts do not
  change.
- The fee-rate fixes RW-04/05/06/07 (rw-2), the run.sh diagnostics RW-24/25 (rw-6): other PRs (order, section 9).
- No mr change: nothing under the helper pathspec (`.cargo Cargo.toml Cargo.lock rust-toolchain.toml vendor crates` of
  mr), so no helper re-pin. The launcher (sitting_spawn.rs) is not touched.

## 2. Spec delta (design/SPEC_ui_refugium_wallet.md)

S1 (R2a). Replace :6274 `- \`locktime\`: 0 (*pending* MD23-14);` with:

    - `locktime`: the after() height when every From member's descriptor is the owner-heir template
      `wsh(or_d(pk(<owner>),and_v(v:pkh(<heir>),after(<h>))))` with the same <h>, <h> is at most the tip's height and below
      500000000; otherwise 0 (MD23-14, amended 2026-12-14 by D9);

S2 (R2a). In the MD23-14 entry (:6523-6526), after "this round." (:6526; "**Recommend (a)**" ends line :6525) append:
"Amended 2026-12-14 (D9, Brian 2026-12-13: heir restore is GUI and signing device only): (b) for the owner-heir template
once its lock is reached; other `after()` and `older()` paths stay (a)."

S3 (R2a, bytes check). In :6287-6288, "whose unsigned transaction has `locktime` 0 and spends" becomes "whose unsigned
transaction has the `locktime` above and spends", and "(`replaceable` true with no locktime)" becomes "(`replaceable`
true)". Nothing else in the paragraph changes.

S4 (R2c). The range sentence at :6305-6306 becomes:
"When the From member's label has more than one part that ends ` any time`, or the `locktime` is a lock height, and that
rate is above the typed Fee rate: "Fee: <fee> sBTC (<typed> to <rate> sat/vB, by the path that signs)"."
(rw-2's S-FEE replaces the next sentence, :6307; see section 9.)

S5 (R2b). After the "The screen states: "Not signed. ..."" sentence (:6310-6313) add:
"When the `locktime` is a lock height <h>: "Not signed. This PSBT can be signed by a path that spends at any time: <each
part of the From member's label that ends ` any time`, verbatim, joined by " or ">, or by the heir's path, whose lock at
block <h> is reached. Refugium Wallet cannot sign or broadcast in this version." (<h> with thousands separators: "block 33,000")."
The slot is filled exactly as the locktime-0 text's slot is (SPEC_screens_plan.md E17: the role words, "Owner").
S6 (Q1). In the sentence at :6310-6313, "Refugium cannot sign" becomes "Refugium Wallet cannot sign".

## 3. Holder-visible texts (exact)

| Id | Where | When | Text |
|---|---|---|---|
| H1 (R2b) | Send Review, last line | `locktime` is a lock height h | `Not signed. This PSBT can be signed by a path that spends at any time: <slot>, or by the heir's path, whose lock at block <h> is reached. Refugium Wallet cannot sign or broadcast in this version.` (owner-heir wallet: `<slot>` = `Owner`; h = 33,000 prints `block 33,000`) |
| H2 (R2b) | same | `locktime` 0 | unchanged (send/texts.rs:88-93) |
| H3 (R2c) | Send Review, fee line | `locktime` is a lock height and the owner-path rate is above the typed rate | the existing range form `Fee: <fee> sBTC (<typed> to <rate> sat/vB, by the path that signs)` (send/texts.rs:124-129); new only in when it shows |

H1 names the unchecked thing (not signed) and the next step (sign with the any-time path or the heir's path; Refugium
Wallet cannot sign). No other screen changes. The GUI's `--network regtest` exists only in a debug build with the
`test-regtest` feature, which no release graph enables (CI policy guards, ci.yml:491-500).

## 4. Code changes (by file; the builder writes the code)

- `crates/refugium-view/src/send/build.rs`: the current layer's hunk minus rw-2's part: `reached_height`,
  `owner_heir_shape`, the `reached_tests` module (`send_selects_only_a_common_reached_height`), `fund(.., lock_height)`
  writing `"locktime": lock_height`, `calls()` passing `reached_height(&call.from, tip.blocks)`, `sweep`/`fund_set`
  passing 0, `bytes_agree(.., lock_height)` comparing `LockTime::from_height(lock_height)`, and the doc comment.
  Add `Built.lock_height: u32` (set from `fund`'s argument). The `descs` spk filter in the same hunk is rw-2's (RW-04).
- `crates/refugium-view/src/send/texts.rs`: a second function for H1, `not_signed_at(parts, h)`; `not_signed` unchanged.
  <h> printed with `dashboard::format::block`.
- `crates/refugium-view/src/send/mod.rs`: `review_of` picks H1 when `built.lock_height > 0`, else H2; `built_rate` passes
  the lock to `rate::shown`.
- `crates/refugium-view/src/send/rate.rs`: `shown(.., lock_set: bool)`: the range shows when
  `(any_time_parts >= 2 || lock_set) && rate > typed`. The action flow calls `built_rate` (action/mod.rs:716), not `rate::shown`; with `built_rate` reading `built.lock_height`
  the action flow needs no change (its Built has 0).
- `crates/mr-gui/Cargo.toml`, `crates/mr-gui/src/args.rs`, `crates/refugium-view/src/create/sitting.rs`: the current
  layer's `test-regtest` hunks as they are (the args.rs test change included). `mr_codec::tip::genesis_time` exists at
  rw's mr-codec pin 1d8e3553 (tip.rs:68).
- `ci/fresh-recovery/wallet_surface/kit_spend.py`: the layer's hunk with `GUI_HEIGHT = 33_000` (OQ-2; comment unchanged).
  Changed from the layer: the GUI signing phase is split. Phase `gui-<holder>` keeps `descriptors(holder)` (signet records,
  HEIGHT) for the signet mode; a new phase `gui-mature-<holder>` calls `descriptors(holder, gui=True)`.
  `orchestrate(work, gui_request=None, holder=None, *, mature=False)` picks the phase. (The layer called
  `descriptors(holder, gui=True)` for every GUI phase, which under R3a would break the signet mode's owner signature.)
  The mature driver (`scripts/visible_wallet_journey.py`, mature mode) calls
  `kit_spend.orchestrate(work, packet, holder, mature=True)`; a driver that keeps the layer's call signs with signet
  descriptors and fails closed ("unexpected heir lock").
- `scripts/offline-sitting-journey.py`: new flag `--visible-wallet-mature` (help: "Run the visible-wallet journey on a
  private regtest chain to the heir's lock and test both holders' signed GUI payment."), mutually exclusive with
  `--visible-wallet`; it sets `spend_kits`. Network `regtest` and `Desktop.begin(heir_height=kit_spend.GUI_HEIGHT)` only for
  it; `--visible-wallet` keeps signet and `begin()`. `Walk(.., reject_lock_warning=<mature>)` as in the layer. The usage
  docstring lists the new flag.
- `scripts/offline_sitting_gui.py`: the layer's hunks (`network=` keyword, `begin(heir_height=None)`, the deadline edit,
  block height "1" only when `heir_height` is set). The layer's hunk also deletes the SH-3 "Refuges page Edit-named
  buttons" print in both modes; no driver reads it (grep 0).
- `scripts/visible_wallet_journey.py`: every network-dependent value is chosen by the mode, never replaced:
  address regex `tb1q`/`bcrt1q`, `restore-sheet --network signet`/`regtest`, `Core` flags `-signet` +
  `-signetchallenge=51`/`-regtest`, the cookie path, the connect wait text, the oracle's `after(HEIGHT)`/`after(GUI_HEIGHT)`,
  the payment's `mine(100)`/mine to GUI_HEIGHT. The mode reaches the bwrap child as a sixth argv item (`signet` or
  `regtest`). In regtest only: `Core.mine` in batches of at most 2048 (layer hunk) and the node flag
  `-checkblockindex=0` with kit_spend.py:36-38's comment (M1).
  - Both modes: after "Build PSBT", `payment()` reads the Review's line that starts `Not signed. ` and the line that
    starts `Fee: ` from the accessibility tree and writes them to `case_dir/review.json` (public text).
  - Signet mode, heir (F1): Liz does not sign. PASS `heir lock-not-reached` when the GUI PSBT's `locktime` is 0 and the
    recorded Not signed line matches `^Not signed\. This PSBT can be signed only by a path that spends at any time: [^.]+\. Refugium Wallet cannot sign or broadcast in this version\.$`;
    otherwise `FAIL visible-wallet heir lock-not-reached`. Brian's signing check stays as on main.
  - Mature mode: before signing, `FAIL visible-wallet heir review-names-heir-path` unless the Not signed line matches
    `^Not signed\. This PSBT can be signed by a path that spends at any time: [^.]+, or by the heir's path, whose lock at block 33,000 is reached\. Refugium Wallet cannot sign or broadcast in this version\.$`
    (built from GUI_HEIGHT), and `FAIL visible-wallet heir review-fee-range` unless the fee line matches
    `^Fee: 0\.[0-9]{8} sBTC \(2\.000 to [0-9]+\.[0-9]{3} sat/vB, by the path that signs\)$`. Then each holder: the layer's
    checks (stage ids `changed-gui-payment`, `gui-payment-locktime`, `wrong-spending-branch`,
    `core-rejected-gui-payment`), with locktime `kit_spend.GUI_HEIGHT`. After a holder's `testmempoolaccept` is allowed,
    the driver checks `getrawmempool` is `[]` and `gettxout <coin txid> <vout>` is not null, then prints
    `EVIDENCE visible-wallet-mature <spending|heir> txid=<GUI txid> locktime=<n> witness-items=<n> testmempoolaccept-allowed=true broadcast=none`
    and `PASS visible-wallet <spending|heir> sign-gui-payment`. A failed mempool or gettxout check is
    `FAIL visible-wallet <label> payment-broadcast`. The label `gui-payment-has-zero-locktime` is gone from both modes.
  - Every FAIL line of this section, in either mode, also sets `ok = False`, so the journey ends with
    `Visible GUI journey failed` and a non-zero exit.
- `scripts/test_offline_sitting_journey.py`: the layer's `PaymentLockTests` class.
- `ci/fresh-recovery/wallet_surface/run.sh` (with its new `ci/fresh-recovery/wallet_surface/mature-evidence-check.sh`): `wallet_features=(--features test-regtest)` only when `$1` is
  `--visible-wallet-mature-only` (layer hunk, condition changed), in both the cache key and the build. A new case
  `--visible-wallet-mature-only` runs the journey with `--visible-wallet-mature` into `$scratch/visible-mature.log`, with
  the same tool check and traceback lines that rw-6 adds to `--visible-wallet-only` (one shared function, see section 9),
  passes through `grep -Ex '(PASS|FAIL) visible-wallet (creation|watch-only|spending|heir) [a-z-]+'` and
  `grep -Ex 'EVIDENCE visible-wallet-mature (spending|heir) txid=[0-9a-f]{64} locktime=[0-9]+ witness-items=[0-9]+ testmempoolaccept-allowed=true broadcast=none'`,
  and on rc 0 calls `bash ci/fresh-recovery/wallet_surface/mature-evidence-check.sh "$scratch/visible-mature.log"`, which requires
  exactly two EVIDENCE lines, one `spending` and one `heir`, and no line matching `^FAIL visible-wallet ` (else
  `FAIL visible wallet mature evidence` and exit 1). Coordinator ruling 2026-12-14, verbatim: "The mature evidence check is its own
  script, `ci/fresh-recovery/wallet_surface/mature-evidence-check.sh <log>`: it exits 0 when the log holds exactly two lines matching
  the EVIDENCE regex above, one `spending` and one `heir`, and no line matching `^FAIL visible-wallet `; otherwise it prints
  `FAIL visible wallet mature evidence` and exits 1. run.sh's mature case calls it on `$scratch/visible-mature.log` after the
  journey's rc 0 (coordinator ruling 2026-12-14, so the check has RED rows without running the journey)."
- `ci/fresh-recovery/fresh-run.sh` (OQ-1): `mature=false`; the `wallet` surface sets `mature=true` when `$mode` is
  `nightly`. After the personal-kit block: if `mature` is true, run
  `bash "$root/wallet_surface/run.sh" --visible-wallet-mature-only`; print `PASS fresh heir GUI payment on a mature chain`
  on rc 0, else `FAIL fresh heir GUI payment on a mature chain` to stderr and `status=1`. No `.github/` edit.
- `ci/fresh-recovery/wallet_surface/README.md`: the layer's section, with "32,000" -> "33,000" and its first sentence
  reworded to name the runner: "Fresh-recovery's nightly `wallet` surface builds the debug GUI and its finalizer with the
  test-only `test-regtest` feature." The GUI backup journey keeps the signet run (`--visible-wallet`).

## 5. Rows (RED on e20d6b2d, then GREEN)

Rust rows are appended to `crates/refugium-view/tests/send.rs` (helper `heir_build(lock, psbt_lock, typed, fee)`: an
owner-heir From member, keys of RATE_OR_D, tip TIP_HEIGHT 324,700, the coin's script and the PSBT's witness_utxo script
both the descriptor's own, the PSBT's locktime `psbt_lock`). They were run here as scratch code on e20d6b2d, then on a
scratch prototype (the layer's build.rs hunk plus a minimal H1/H3); nothing of either is committed. The four rows and `heir_build` do not exist in the base; their full text is Appendix H.

Command (RED and GREEN):
`nix develop .# -c cargo nextest run --locked -p refugium-view --test send --lib -E 'test(/^send_heir_/) | test(send_selects_only_a_common_reached_height)'`

| Row (test fn) | Covers | e20d6b2d (run) | GREEN expected (prototype run) |
|---|---|---|---|
| `send_heir_lock_reached_sets_locktime` | R2a, R2b, R2d-1 | FAIL: `the locktime argument` left `Number(0)` right `Number(324700)` | PASS: locktime 324700; Not signed = H1 with `Owner`, `block 324,700` |
| `send_heir_psbt_locktime_must_match` | R2a bytes check (S3) | FAIL: same locktime assertion | PASS: Core's PSBT at locktime 0 stops Build, no Review |
| `send_heir_lock_reached_fee_range` | R2c (S4) | FAIL: `Err(["Bitcoin Core built a transaction that does not match what this screen shows, so Refugium did not keep it. Nothing was saved."])` | PASS: `Fee: 0.00000340 sBTC (2.000 to 2.098 sat/vB, by the path that signs)` |
| `send_heir_lock_one_block_ahead_keeps_zero` | R2d-2 | PASS (guard) | PASS; plant "delete `u64::from(*h) > tip \|\| `" FAILS it (left `Number(324701)`), run |
| `send_selects_only_a_common_reached_height` (build.rs unit, layer) | R2a rule | absent | PASS; the same plant FAILS it (left 101, right 0), run |

Run results here: e20d6b2d `4 tests run: 1 passed, 3 failed` (rc 100); prototype `send_heir_*` 4/4 PASS and the layer row
PASS; plant run rc 100 with the two FAILs above. In the prototype, five rows of the full refugium-view suite fail (rw-2's three
`review_fee_line_*` rows, `scpp_action_step2_fee_rate` and `cx1205_rwb3_review_rate_from_local_psbt`), all because the
layer's build.rs hunk carries rw-2's spk filter; rw-2 changes those rows itself (section 9).

Other rows:

| Row | Covers | Command | e20d6b2d (run) | GREEN expected |
|---|---|---|---|---|
| `explicit_network_reaches_the_ui_child` (args.rs, layer change) | `--network regtest` only under the feature | `nix develop .# -c cargo nextest run --locked -p mr-gui --features test-regtest --lib -E 'test(explicit_network_reaches_the_ui_child)'` | rc 101: `the package 'mr-gui' does not contain this feature: test-regtest` | PASS with the feature; PASS without it (workspace run, `Mode::Usage`) |
| `test_mature_drill_does_not_acknowledge_a_lock_warning` | mature drill refuses KEEP APPROVED LOCKS | `python3 -B scripts/test_offline_sitting_journey.py PaymentLockTests` | rc 1: `TypeError: Walk.__init__() got an unexpected keyword argument 'reject_lock_warning'` | OK (1 test) |
| argparse | the new flag | `python3 -B scripts/offline-sitting-journey.py /nonexistent brian-liz --gui --visible-wallet-mature` | rc 2: `unrecognized arguments: --visible-wallet-mature` | gets past argparse (then fails on `/nonexistent`, not rc 2 usage) |
| J1: GUI backup journey on the head (signet mode) | F1; memory gui-backup-journey-must-pass-1209 | `gh workflow run gui-backup-journey.yml --repo bg002h/refugium-wallet --ref fix/rw-daybreak-heir-payment` | main 12-09 run 48246739958: `FAIL visible-wallet heir gui-payment-has-zero-locktime` | `PASS visible-wallet heir lock-not-reached` and `PASS visible-wallet spending sign-gui-payment`; plant (the same tip plant) gives `FAIL visible-wallet heir lock-not-reached`; the plant is run locally with `ci/fresh-recovery/wallet_surface/run.sh --visible-wallet-only` on the planted tree (a dispatch of a planted branch is a push) |
| J2: R-FG (section 7) | RW-02 funds gate, OQ-1, OQ-2, M1 | section 7 | mode absent | section 7's lines |

Mature evidence check rows (RED on c45bf419: the script does not exist, `bash` exits 127 with
`bash: ci/fresh-recovery/wallet_surface/mature-evidence-check.sh: No such file or directory`). Each row first writes a canned log
`$L` with `printf`, using the EVIDENCE lines of section 7 with `<T>` = `abababababababababababababababababababababababababababababababab`
(`SP` is the `spending` line, `HE` the `heir` line), then runs `bash ci/fresh-recovery/wallet_surface/mature-evidence-check.sh "$L"`.
Run on a prototype of the script outside the worktree, with the output and rc below:

| Row | Log `$L` | Output | rc |
|---|---|---|---|
| E1 | `printf '%s\n%s\n%s\n' "$SP" "$HE" 'FAIL visible-wallet heir review-fee-range' > "$L"` | `FAIL visible wallet mature evidence` | 1 |
| E2 | `printf '%s\n%s\n' "$SP" "$HE" > "$L"` | none | 0 |
| E3 | `printf '%s\n' "$SP" > "$L"` | `FAIL visible wallet mature evidence` | 1 |

**Which row turns the memory's stage green:** J1. The heir stage that main prints as
`FAIL visible-wallet heir gui-payment-has-zero-locktime` prints `PASS visible-wallet heir lock-not-reached` in the
gui-backup-journey (the lock cannot be reached on the ~102-block private signet, F1), and the heir's signed payment is
proven by J2's `PASS visible-wallet heir sign-gui-payment`. If J1 is red at a creation stage
(`requires-steel-after-verified-photo`, owned by RW-2), that is reported, not fixed here.

## 6. Tests that change

- `crates/mr-gui/src/args.rs` `explicit_network_reaches_the_ui_child`: "regtest" leaves the refusal list; a cfg pair
  asserts Launch with the feature and Usage without (layer hunk).
- `crates/refugium-view/src/send/rate.rs` unit test `paid_rate_needs_path_information` (rw-2's): it needs the new
  `lock_set` argument (3 call sites).
- `crates/refugium-view/tests/send.rs`: four rows and `heir_build` appended; no existing row changes (every existing Build
  is not owner-heir-at-a-reached-lock, so its locktime stays 0; `send_call_arguments` keeps `"locktime": 0`).
- `crates/refugium-view/src/send/build.rs`: new `reached_tests` module.
- `scripts/test_offline_sitting_journey.py`: new class `PaymentLockTests`.
- Regtest rows (scripts/regtest.sh): none read Send's locktime on an owner-heir-at-reached-lock From (regtest_send.rs
  uses shape 1 `older(26280)`; regtest_screens.rs's heir spends are built by its own fixture), so none change. The
  builder runs them on the head (section 8).

## 7. Funds gate R-FG (before rw-7 leaves draft; only this run closes the gate)

Command (on the PR head; dispatch is nightly mode, so the `wallet` surface runs the mature step, OQ-1):

    gh workflow run fresh-recovery.yml --repo bg002h/refugium-wallet --ref fix/rw-daybreak-heir-payment
    gh run list --repo bg002h/refugium-wallet --workflow fresh-recovery.yml --branch fix/rw-daybreak-heir-payment --limit 1 --json databaseId,headSha,conclusion
    gh run watch <databaseId> --repo bg002h/refugium-wallet --exit-status
    gh run view <databaseId> --repo bg002h/refugium-wallet --log > rfg.log
    grep -E 'fresh-v1 mode=nightly|Z [0-9a-f]{40}$|MR_SITTING |Bitcoin Core daemon version|visible-wallet|EVIDENCE|fresh heir GUI payment|PASS fresh-wallet' rfg.log
    gh run download <databaseId> --repo bg002h/refugium-wallet -n fresh-revisions

It passes only when all hold, pasted verbatim into the PR and the gate report:
- `headSha` is the PR head, and the revision line printed right after `fresh-v1 mode=nightly` is that sha;
  `Bitcoin Core daemon version v31.1.0`; the `fresh-revisions` file's `<rev> mnemonic-refugium` line is pasted with the
  `MR_SITTING <sha256>` line (fresh-recovery builds mr at origin HEAD, ci-fresh.sh:35, not at
  `ci/regtest/recovery-helper.rev`; the pinned-helper evidence is section 8's `scripts/recovery-drill.sh` run).

  R-FG and the helper pin (coordinator ruling 2026-12-14): fresh-recovery builds mr at origin HEAD (ci-fresh.sh:35), not at the pin. R-FG
  passes only when that mr revision has the pinned helper's tree: in an mr clone, `git diff --quiet <pin> <rev> -- .cargo Cargo.toml
  Cargo.lock rust-toolchain.toml vendor crates` exits 0, where <pin> is the rw head's `ci/regtest/recovery-helper.rev` and <rev> is the
  `fresh-revisions` file's `mnemonic-refugium` line (the pathspec of `ci/regtest/check-recovery-helper.sh`). Non-zero: re-pin rw first
  (`C/briefs/repin-rw-helper-1209.md`) and dispatch again.

- `PASS visible-wallet spending sign-gui-payment` and `PASS visible-wallet heir sign-gui-payment`, and no `FAIL
  visible-wallet` line.
- `EVIDENCE visible-wallet-mature spending txid=<T> locktime=33000 witness-items=2 testmempoolaccept-allowed=true broadcast=none`
- `EVIDENCE visible-wallet-mature heir txid=<T> locktime=33000 witness-items=4 testmempoolaccept-allowed=true broadcast=none`
  with the same `<T>` on both lines (the GUI txid; the driver checked each signed txid equals the unsigned one).
- `PASS fresh heir GUI payment on a mature chain`, and `conclusion` `success`.

## 8. Build gate

- `C/scripts/build-gate.sh <worktree> e20d6b2d` (rw section of build-gate.conf; `receipt = full`): fmt, clippy, nextest,
  doc tests, xvfb, w38, clippy-gui-ui, deny, codec checks, unwrap deny, run-decision, code-docs, clippy-regtest,
  no-regtest-in-release (must stay 0 with mr-gui's new feature), no-regtest-dep, mutation. Paste `gate-receipt.sh check`.
- Not in that gate, run on the head and pasted: the args row with `--features test-regtest` (section 5);
  `nix develop .# -c cargo clippy --locked -p mr-gui --features test-regtest --all-targets -- -D warnings`;
  `python3 -B scripts/test_offline_sitting_journey.py`; `scripts/recovery-drill.sh` with Core 31.1 as ci.yml:589-592;
  `scripts/regtest.sh` on Core 31.1; J1 and J2 (section 5, 7).
- Journey CI: drivers change (run.sh, fresh-run.sh, kit_spend.py and the three journey scripts), so the drill,
  fresh-recovery (J2) and the GUI backup journey (J1) run on the head before merge. No mr crate or launcher change, so
  no helper re-pin.

## 9. Order and shared hunks

Lands after rw-6 and rw-2; rebase on each.
- rw-6 (RW-24/25): run.sh's `--visible-wallet-only` case (:128-136 here, in the `case` block :127-140): rw-6 adds the signing-tool check and the
  traceback lines. rw-7 moves that case body into one function used by both `--visible-wallet-only` and
  `--visible-wallet-mature-only`, so it rewrites rw-6's lines. rw#308 edits `run_personal_kits` (:113-125): adjacent, not
  shared. rw-7's `wallet_features` lines sit in `build_wallet_bin` (:44-62), which neither touches.
- rw-2 (RW-04/05/06/07): `send/build.rs` `fund()` (:715-790): rw-2 adds the `descs` spk filter; rw-7 adds the
  `lock_height` argument, the `locktime` parameter and the `bytes_agree` call in the same function. `send/rate.rs`
  `shown()` (:62-78): rw-2 adds the `any_time_parts == 0` guard, rw-7 the lock condition. SPEC :6300-6307: rw-2's S-FEE
  sentence (:6307) follows rw-7's S4 range sentence (:6305-6306) in the same paragraph. `tests/send.rs`: rw-2 rewrites the
  `rate_fee_line` helper (:2010-2080); rw-7 appends at the end and has its own helper.

## 10. Review class

`review-class.sh` on a temporary commit touching the 18 files above (then reset): B (send/build.rs, send/mod.rs,
send/rate.rs, send/texts.rs, create/sitting.rs), C (mr-gui/src/args.rs), D (12). Class **B, +A by override** (H1 is new
holder text; the spec changes). Review: Opus FIX review (funds path), s1 design/threat slice with executed probes, s2
tests-can-fail against mutation survivors.

## 11. WORDING_REVIEW rows (mr design/WORDING_REVIEW.md)

- **RW7-W1** (H1, the Review's Not signed text when the locktime is a lock height (R2b); rw-7; source refugium-wallet
  design/FIX_rw_daybreak_heir_payment.md section 3; status: PROPOSED)
- **RW7-W2** (S4, the fee range rule extended to a lock height (R2c); rw-7; source the same doc section 2; status: PROPOSED)
- **RW7-W3** (S1-S3 and S6, the `locktime` argument, the MD23-14 amendment and the bytes-check sentence (R2a); rw-7; source the
  same doc section 2; status: PROPOSED)

## 12. Proposed FOLLOWUPS lines (listed only; direct-pushed after rw-7 merges)

    - [rw-gui-taproot-send] status=open grade=M kind=funds owner=gui-taproot-send filed=2026-12-14 src=coordinator/agent-reports/author-fix-rw-heir-payment-1214.md refs=rw-heir-other-preset-after-paths repo=rw :: GUI taproot Send is its own later phase (Brian 2026-12-14, BRIAN-1 option (a)): no holder of an owner-heir-tr wallet, the heir included, can make a GUI payment; Send refuses -tr members (MD23-17) with the taproot text, unchanged by rw-7.
    - [rw-heir-other-preset-after-paths] status=open grade=M kind=funds owner=none filed=2026-12-14 src=coordinator/agent-reports/grade-daybreak-rw-1214.md#rw-02-ruling repo=rw :: Send sets a reached after() locktime only for the owner-heir template; heirs of 2of3-heir, 3of5-2heirs and custom after()/older() paths still get locktime 0 and the Review says only any-time paths sign.
    - [rw-mrgui-test-regtest-ci] status=open grade=M kind=test owner=none filed=2026-12-14 src=coordinator/agent-reports/author-fix-rw-heir-payment-1214.md repo=rw :: No CI job builds mr-gui with test-regtest: its args.rs cfg branch and clippy under the feature run only in rw-7's local gate and in fresh-recovery's mature build (policy's clippy-regtest covers refugium-node and refugium-view only).

Status change: 9320 `rw-gui-journey-heir-no-script-check`: closed by rw-7. The grade's `rw-visible-mature-drill-budget`
is answered by OQ-1 and is not filed.

## Appendix H. Heir rows (verbatim from the FIX author's scratch file)

```rust

// ---- rw-7 (RW-02; grade R2a-R2d): the heir path of an owner-heir wallet ---------------
// Scratch RED rows for design/FIX_rw_daybreak_heir_payment.md (appended to tests/send.rs).

const HEIR_OWNER: &str =
    "[9a6a2580/270028h/1h/0h/1/0]033919738faf405d3dd9906ede0a0b13942aa5e6ba1ce9906a5dd4b4cc08b24d98";
const HEIR_HEIR: &str =
    "[5d388376/270028h/1h/1h/1/0]037aaef61941a909ec503895dcfd334918ae62138361f3224d328348c0bc06de18";
const HEIR_OWNER_C: &str = "038f7b26a68bdc08f7f57f085c0eb715438b0b2ef1a6146f883d4d7fe33ad3801a";
const HEIR_HEIR_C: &str = "03700c4c1d8eb7bb4d654787155e15ecd3cc248c35bb0fa350fb41877047803185";

fn owner_heir(owner: &str, heir: &str, h: u32) -> String {
    format!("wsh(or_d(pk({owner}),and_v(v:pkh({heir}),after({h}))))")
}

/// A Build of an owner-heir member (0, 0) whose lock is `after(lock)` on a tip of
/// TIP_HEIGHT (324,700); Core's PSBT carries `psbt_lock`. Returns the
/// `walletcreatefundedpsbt` named arguments and the Review's (fee line, Not signed text), or
/// the result lines when no Review shows.
fn heir_build(
    lock: u32,
    psbt_lock: u32,
    typed: &str,
    fee: &str,
) -> (
    serde_json::Map<String, Value>,
    Result<(String, String), Vec<String>>,
) {
    use miniscript::{DefiniteDescriptorKey, Descriptor, bitcoin::Psbt};
    let receive = owner_heir(HEIR_OWNER, HEIR_HEIR, lock);
    let change_desc = owner_heir(HEIR_OWNER_C, HEIR_HEIR_C, lock);
    let paths = format!(
        "@0 any time; @1 from height {} (reached)",
        refugium_view_fmt(lock)
    );
    let descs = vec![
        wd(&member(0, &paths), &receive, false),
        wd("", &change_desc, true),
    ];
    let script = receive
        .parse::<Descriptor<DefiniteDescriptorKey>>()
        .unwrap()
        .script_pubkey();
    let outs = [
        send_support::out_desc(1, 0, "0.00200000", 1, &[&receive], Some(&receive))
            .replace(&coin_script().to_hex_string(), &script.to_hex_string()),
    ];
    let (mut s, b, m, mut node, sc) = watching_set(descs, &outs);
    assert!(s.choose_from(&b, &m, &node, 0), "From member (0, 0)");
    assert!(!s.edit_pay_to(PAY));
    assert!(!s.edit_amount("0.0015"));
    assert!(!s.edit_fee(typed));
    script_tip(&sc);
    script_validate(&sc, PAY, true);
    script_addressinfo(&sc, PAY, false);
    sc.reply(
        Method::DeriveAddresses,
        json!(["tb1qm8ad5ythkz7k5fhls2ta42j0szpzm9vyhj5avf7m4305thrkf8gq0md5fu"]),
    );
    sc.reply_text(Method::GetReceivedByAddress, "0.00000000");
    script_unspent(&sc, &outs);
    let fee_sats = send::parse_amount(fee).unwrap();
    let change = send::amount_string(50_000 - fee_sats);
    let outputs = [
        (PAY, "0.00150000"),
        (
            "tb1qm8ad5ythkz7k5fhls2ta42j0szpzm9vyhj5avf7m4305thrkf8gq0md5fu",
            change.as_str(),
        ),
    ];
    let inputs = ["0.00200000"];
    let mut p = Psbt::deserialize(&fixture_psbt(&outputs, &inputs)).unwrap();
    p.inputs[0].witness_utxo.as_mut().unwrap().script_pubkey = script;
    p.unsigned_tx.lock_time = miniscript::bitcoin::absolute::LockTime::from_height(psbt_lock).unwrap();
    script_funded_psbt(&sc, fee, 1, &p.serialize());
    script_decode_weight(&sc, &outputs, &inputs, fee, Some(500));
    build(
        &mut s,
        &b,
        &m,
        &mut node,
        &sc,
        &Constructed::address("tb1qm8ad5ythkz7k5fhls2ta42j0szpzm9vyhj5avf7m4305thrkf8gq0md5fu"),
    )
    .unwrap();
    let (_, params) = funded_call(&sc);
    let v = view(&s, &b, &m, &node);
    let review = match v.review {
        Some(r) => Ok((
            r.lines.iter().find(|l| l.starts_with("Fee: ")).cloned().unwrap(),
            r.not_signed,
        )),
        None => Err(v.result),
    };
    (params, review)
}

fn refugium_view_fmt(h: u32) -> String {
    let d = h.to_string();
    let mut out = String::new();
    for (i, c) in d.chars().enumerate() {
        if i > 0 && (d.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// R2d row 1 (R2a, R2b): the lock is reached (h == the tip): `locktime` is h and the Not
/// signed text names the heir's path.
#[test]
fn send_heir_lock_reached_sets_locktime() {
    let (params, review) = heir_build(324_700, 324_700, "1.5", "0.00000340");
    assert_eq!(params["locktime"], json!(324_700), "the locktime argument");
    let (_, not_signed) = review.unwrap();
    assert_eq!(
        not_signed,
        "Not signed. This PSBT can be signed by a path that spends at any time: Owner, or by the heir's path, whose lock at block 324,700 is reached. Refugium Wallet cannot sign or broadcast in this version."
    );
}

/// R2d row 2: h == tip + 1 keeps `locktime` 0 and the unchanged text.
#[test]
fn send_heir_lock_one_block_ahead_keeps_zero() {
    let (params, review) = heir_build(324_701, 0, "1.5", "0.00000340");
    assert_eq!(params["locktime"], json!(0), "the locktime argument");
    let (_, ns) = review.unwrap();
    assert_eq!(ns, not_signed("Owner"));
}

/// R2c: the lock is reached, a typed rate below the owner path's rate: the range.
#[test]
fn send_heir_lock_reached_fee_range() {
    let (_, review) = heir_build(324_700, 324_700, "2", "0.00000340");
    let (fee, _) = review.unwrap();
    assert_eq!(
        fee,
        "Fee: 0.00000340 sBTC (2.000 to 2.098 sat/vB, by the path that signs)"
    );
}

/// R2a bytes check: the lock is reached but Core's PSBT carries locktime 0: Build stops.
#[test]
fn send_heir_psbt_locktime_must_match() {
    let (params, review) = heir_build(324_700, 0, "1.5", "0.00000340");
    assert_eq!(params["locktime"], json!(324_700), "the locktime argument");
    assert!(review.is_err(), "no Review: {review:?}");
}
```
