# Bug hunt 2026-11-25 (Fable): refugium-wallet

Report-only review of `refugium-wallet` at `4c15de8`, part of a constellation-wide hunt across all 11 bg002h repositories. Nothing in this repository was changed by the hunt; this file is the only addition.

**How it was done.** Eight Fable reviewers each audited an area (one of them the boundaries between repositories), reproducing what they could with locally built binaries or scratch tests that were not committed. Three further Fable verifiers then tried to disprove every High and Medium finding (and several Low ones) and re-graded them. Grades below are the verifiers' final grades where they ran.

**Grades.** Critical: can lose funds or leak a seed in ordinary use. High: wrong wallet, addresses or keys, or secret exposure, plausible in normal use, or recovery broken. Medium: needs an unusual but realistic input, or fails in a way a careful user might not notice. Low: fails closed, hardening, or a small exposure. Info: context, not a bug.

**Categories.** security (secret or key exposure, injection, integrity of what is trusted), funds (wrong address, amount, descriptor or recovery that could lose or strand coins), other.

**Status.** "Confirmed (reproduced)" means a command or test showed it. "Confirmed by reading" means the code path was traced but not executed. "Reviewer-confirmed, not re-verified" means the first reviewer reproduced or read it and no verifier re-checked it.

**Totals:** 4 Low. No Critical findings.

## Summary

| ID | Grade | Category | Status | Finding |
|---|---|---|---|---|
| wallet#1 | Low | funds | Confirmed (reproduced) | Create step 9 can show (and accept a tick for) one Refugium's first address on another |
| X3 | Low | security | Confirmed (reproduced) | The mr-codec pin `2c67ceb` is behind security fixes (E102: a time lock reads "open" one block early) |
| wallet#3 | Low | funds | Confirmed by reading | Refresh, Move forward and Send do not check the decoded PSBT; only the move-in does |
| wallet#4 | Low | other | Reviewer-confirmed, not re-verified | Some mr calls block the UI thread (spawned codec thread joined in place) |

IDs: `md#`, `mk#`, `ms#`, `toolkit#`, `G`, `refugium#`, `wallet#`, `E`, `T`, `SH#`, `M` are per-repository findings; `X` findings are at a boundary between repositories and appear in every report they touch.

## Findings

## wallet#1: Create step 9 can show (and accept a tick for) one Refugium's first address on another

**Grade:** Low · **Category:** funds · **Status:** Confirmed (reproduced)

**Reviewer write-up** (source: `wallet`)

### 1. Create step 9: the first address of one Refugium can be shown, and ticked, on another

- Severity: **Medium**
- Status: **CONFIRMED** at the model level (test below). That the window can replace the Create model while the job
  runs is from reading `mr-gui` (no gate found), not from a GUI run.

#### Evidence

- `crates/refugium-view/src/create/first_address.rs:322-343` `finish_first_address`: the only staleness test is
  `wallet != (m.late.k, m.late.e)` (line 335). The result carries no card, set id or generation.
- Every other late result in Create is tied to the model's generation: `finish_mint`
  (`crates/refugium-view/src/create/mod.rs:4222`), `finish_path_call` (`mod.rs:3964`), and a model loaded from a file
  deliberately moves it (`crates/refugium-view/src/create/draft.rs:368` `m.generation = self.generation + 1`). Step 9's
  job is the one that was left out.
- The window replaces the Create model with no test of a running node job:
  `crates/mr-gui/src/save_load.rs:1230-1234` (`JobDone::Open` -> `finish_with(.., &mut ctl.model, ..)`),
  `save_load.rs:1252-1253` (`JobDone::Continue` -> `finish_continue`), which ends in
  `crates/refugium-view/src/saveload/model.rs:1806` `*create = model;`. `grep -n "job_line()\|\.running()"` over
  `crates/mr-gui/src/save_load.rs` and `save_load/*.rs` finds no node-job gate.
- The late result is then taken by whatever model is there: `crates/mr-gui/src/create_round.rs:1060-1070`
  `first_ended`.
- The job has no read timeout (`crates/refugium-node/src/http.rs:109-112`, by design), so it lasts as long as Core
  takes to answer `getblockchaininfo` and `deriveaddresses`, plus mr's `export` and `address`.

#### User impact

The holder presses "Show the first address" on setup A, and before the answer arrives closes A and opens setup B (a
file with several setups needs no password for the second one). If B's chosen wallet has the same (k, e), usually
(0, 0), B's step 9 shows A's address as B's checked first address, with "mr and Bitcoin Core agree", and accepts the
tick that records step 9 as done in B's file. A first deposit meant for B then goes to A's Refugium. It is the holder's
own address, so the coins are recoverable only if A's kits were really engraved and kept; if A was an abandoned draft
they may not be. The window is narrow (the job must outlast a close and an open), which is why this is Medium and
not High. A slow or busy node widens it.

#### Reproduction

Two lines appended to `crates/refugium-view/tests/create_6_9.rs` (it holds the helpers), then:

```
cd /home/user/refugium-wallet
CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/work-rw/target \
  cargo test -p refugium-view --test create_6_9 --locked -- zz_bughunt --nocapture --test-threads 1
```

The test starts A's job (`preset_step9()`), runs it against the scripted Core, replaces the model with a second Minted
setup (`bmo_minted()`, e worked out as 0) as `finish_continue` does, then hands A's result to `finish_first_address`:

```
test zz_bughunt_first_address_of_item_a_lands_on_item_b ...
BUGHUNT item B card[0] = mr1q2qyqggqpzt6hkvsyppqqxpxfgnxjacqqqv65qhsjdx5fvqccl39qqp205uuzuve9xl
BUGHUNT item A card[0] = mr1q2qyyter2scsqz8l40veqyppqqxpxpgnxjakqqn88sqhsjdx5fvq46wyrwcc7fysh2jx3q0s
BUGHUNT address shown on item B = Some("tb1qpa9tgjmjwlauwrnny0c5g5am9xgxmcznk4pgyx5pav2gavml3tlstfsw2n") ; item A's address = tb1qpa9tgjmjwlauwrnny0c5g5am9xgxmcznk4pgyx5pav2gavml3tlstfsw2n
BUGHUNT tick accepted on B = true
ok
```

#### Fix direction

Carry the model's `generation` (or the card's digest) in `FirstAddressCall` / `FirstAddressDone` and drop a result
whose value differs, as `finish_mint` does. Not in `design/FOLLOWUPS.md` (searched "first address" with stale,
generation, race, open).

**Verifier re-check** (source: `verify-3`)

### wallet#1 — Create step 9 can show one Refugium's first address on another

- Verdict: **CONFIRMED-but-downgraded**. Grade: **Low**. Category: **funds**.
- Model level: re-run independently from a scratch copy of the repo (`work-v3/rw`, the reviewer's two tests in
  `crates/refugium-view/tests/create_6_9.rs`): `cargo test -p refugium-view --test create_6_9 --locked -- zz_bughunt`
  gives `BUGHUNT address shown on item B = Some("tb1qpa9t…tfsw2n") ; item A's address = tb1qpa9t…tfsw2n`,
  `BUGHUNT tick accepted on B = true`, `2 passed` (`work-v3/rw-run.log`). Cause as stated:
  `crates/refugium-view/src/create/first_address.rs:335` compares only `(k, e)`; no generation, set id or card.
- GUI reachability (read, not run; no Slint run possible here): there is no gate, so it is reachable, but the path
  is long. The header Close is shown whenever a file is open (`crates/mr-gui/ui/shell.slint:469,492`, no job test),
  and `close_item` (`crates/mr-gui/src/save_load.rs:726-771`) does not look at the node job. But every route that
  replaces the model also closes the file: `press_close_with` ends in `end_item` + `close()`
  (`crates/refugium-view/src/saveload/model.rs:1924-1926`, "Close closes the file too"), and `end_item` sets
  `*create = CreateModel::new()` (`model.rs:2006`), where `finish_first_address` returns early (`minted` is `None`,
  `first_address.rs:331`). So the late result is taken only if it arrives after all of: Close, "Open saved work",
  the password typed, the open job (argon2), the list row, the Continue question and its replay job
  (`save_load.rs:1252-1253` -> `model.rs:1806`). The reviewer's "needs no password for the second one" is wrong:
  the file was closed. A re-mint in the same window is not a route (Mint needs the node lock the job holds,
  `create/mod.rs:4205`).
- So the node call (`getblockchaininfo` / `deriveaddresses`, no read timeout, `refugium-node/src/http.rs:109-112`)
  must stay pending for many seconds and then succeed, the holder must switch setups meanwhile, and B must have
  the same `(k, e)`. The result is the holder's own other Refugium's address. Real defect, narrow race; the one-line
  fix (carry the generation, as `finish_mint` does) is still worth making.

## X3: The mr-codec pin `2c67ceb` is behind security fixes (E102: a time lock reads "open" one block early)

**Grade:** Low · **Category:** security · **Status:** Confirmed (reproduced)

**Reviewer write-up** (source: `wallet`)

### 2. Cross-repo: the pinned mr-codec (alpha.1, `2c67cebf`) is behind security fixes made in mnemonic-refugium since

- Severity: **Low** in the wallet as it stands (each wallet path has a second check); the upstream rows are graded
  funds-path there.
- Status: **CONFIRMED** for `record_plates` (test below); the rest is from `git -C /home/user/mnemonic-refugium log
  2c67ceb..HEAD` (158 commits) and the diffs, not re-run.
- **Cross-repo**: mnemonic-refugium (fixes), refugium-wallet (pin in `Cargo.toml:45`, `Cargo.lock:2982-2984`).

#### What the wallet's pin lacks

| mr commit | Fix | Does the wallet call it? |
|---|---|---|
| `7ec17c9` (`design/FIX_sec_record_plates_checks.md`, "Class: funds path") | `api::record_plates` refuses a record whose fingerprint no seat at its path declares, and a misbound `@i=` record; before it, a plate of another key is returned at Ok | Yes: `crates/refugium-view/src/create/finish.rs:58`, `create/late.rs:31`, and through them Restore's held inputs |
| `34abe18` (E102) | A time lock equal to the tip's median time is not reached (BIP 113); the pin says "open now" / `reached` one block early (`handout.rs:610`, `plan_analysis/paths.rs:101`, `spending.rs:276`) | Yes, through `api::address`, `api::export` labels and `api::create` text |
| `3344f8a` (E101) | Every create run prints the card check (seat-swap exposure) | Yes (`api::create`); already open in rw FOLLOWUPS as `rw-mrgui-card-check-row`, listed only for completeness |
| `a4cc2cc` | The two-kits theft line also prints when one list spells the seed `B#<fp>` | Yes (`api::create` prints it) |
| `875441d` | An index-s ms1 string is refused as the secret share | Only where a sitting reads seeds |
| `6e584a2` (E103), `6a13158`, `4c13e3a` | lost verdict, `export --next`, `--root` record check | No call found in the wallet |

#### User impact

For `record_plates`: Restore still refuses such a plate, because its Check runs `api::verify` before `api::export`
(`crates/refugium-view/src/restore/check.rs:182-204`), and Create's step 9 uses the Mint's own pinned keys
(`create/finish.rs:11-22`), so no foreign record reaches it. So no wrong address was produced in the wallet; the
exposure is a missing first refusal, and step 9 itself calls `export` and `address` with no `verify`
(`create/first_address.rs:204`, `231`), which upstream says accepts such a plate. For E102 the wrong text lasts one block.

#### Reproduction (record_plates, at the wallet's pin)

Same command as finding 1; the test is upstream's `api_record_plates_refuse_foreign_fingerprint_record` fixture
(card `mr1q2qyyter2s...`, REC0 with `9a6a2580` replaced by `deadbeef`). At mnemonic-refugium HEAD this is refused with
code 1; the wallet's pinned crate returns a plate:

```
test zz_bughunt_pin_record_plates_foreign_fingerprint ...
BUGHUNT pinned mr-codec record_plates(foreign fingerprint) = Ok(["@0=mk1qp2c9hpqqsqs464zat02m0h0lcpue0vssqygrqyqsqygpqyqsqyqgdv8eutaeecz7qknq3hrhwuhnmh73lskjz9v2ghy7pcgycnwfl3gdcsk mk1qp2c9hppgwfe0xylqnymu87dk285xpcr597g4eyzh29tyvrw9ejqgqhkrlw43s0dmzrjhavp078mwhgwft54vzmcacyu89acxvntqzhey"])
ok
```

#### Fix direction

Bump the pin to a mnemonic-refugium master at or after `875441d` (repeat its miniscript `[patch]` rev, re-check
`Cargo.lock`), and take the new refusal texts into `create/finish.rs:62` (open FOLLOWUPS `rw146-s1-m1-record-plates-prefix`
is about that same line).

**Reviewer write-up** (source: `cross`)

### X3. refugium-wallet's mr-codec pin (`2c67ceb`, 2026-11-21) is behind four security fixes in mr-codec

- **Severity:** Medium
- **Status:** SUSPECTED for behaviour (wallet not built: no vendored sources offline); the missing commits are
  CONFIRMED by `git -C mnemonic-refugium log 2c67ceb..HEAD -- crates/mr-codec/src`
- **Repos:** refugium-wallet, mnemonic-refugium
- **Evidence:** `refugium-wallet/Cargo.toml:45` pins `2c67cebf`. Missing, with the wallet's use of the code:
  - `7ec17c9` (2026-11-23) `api::record_plates` refuses a record whose fingerprint no seat at its path declares,
    and a misbound record ("never puts the card's fingerprint on a record"). The wallet calls `api::record_plates`
    in Create's finish and Restore (`crates/mr-gui/src/create_round.rs:1113`, `restore_round.rs:107`).
  - `34abe18` (2026-11-23, sec-timelock-mtp-strict, E102): a time lock equal to the tip's median time was reported
    reached (`plan_analysis/paths.rs`: `value <= tip.median_time` became `<`; `spending.rs`, `handout.rs`). Consensus
    needs lock time < MTP. The wallet uses `mr_codec::eval`, `hot`, `tip`, `guard` for its dashboard.
  - `6a13158` (2026-11-23, sec-export-next-shape0-seats): `export --next` put another seed's key at shape 0's `@j`
    in the printed descriptors of an addendum. The wallet calls `api::export` (17 call sites).
  - `4c13e3a` root-record-check-excluded-seats, `a4cc2cc` two-kits same-seed rule, `875441d` index-`s` ms1 refusal,
    `6e584a2`/`3344f8a` lost-or-stolen and card-check texts (E101, E103).
- **Impact:** the GUI wallet gives answers the CLI built from the same repository no longer gives: plates made for
  a record of another wallet, descriptors with a wrong seat key on an addendum `--next`, a lock shown open one
  second early.
- **Not in the wallet's FOLLOWUPS** as a pin item (only `rw-mrgui-card-check-row` for E101 is filed).
- **Fix direction:** bump the pin to mr master, then re-run the wallet's parity rows.

**Verifier re-check** (source: `verify-3`)

### X3 — refugium-wallet's mr-codec pin `2c67ceb` misses security fixes

- Verdict: **CONFIRMED-but-downgraded**. Grade: **Low**. Category: **security**. (Same as wallet.md #2, graded Low there.)
- Pin: `refugium-wallet/Cargo.lock:2982-2984`. All eight named commits are after it
  (`git merge-base --is-ancestor 2c67ceb <c>` true for each). Per commit, with the wallet's reach:
  - `7ec17c9` record_plates: reproduced at the pin (`zz_bughunt_pin_record_plates_foreign_fingerprint` returns
    `Ok(["@0=mk1qp2c9hp…"])`, `work-v3/rw-run.log`). But the wallet only passes the Mint's own pinned keys
    (`create/finish.rs:17-18,58`, `create/late.rs:31`), from which that card was minted, and Restore runs
    `api::verify` before `api::export` (`restore/check.rs:182-190`). No route to a wrong plate found.
  - `34abe18` (E102): reached (`handout.rs`, `plan_analysis/paths.rs`, `spending.rs`: `<=` became `<`). A time lock
    equal to the tip's median time shows open one block early; a spend then is refused by the node. Low.
  - `6a13158` export `--next`: **not reached**. The wallet builds `ExportRequest` with `..ExportRequest::default()`
    (`restore/check.rs:103-112`); `next` is never set. cross.md's "17 call sites" overstates this.
  - `4c13e3a` (`create --root`), `6e584a2` (lost verdict text): no wallet call found.
  - `3344f8a` (E101 card check), `a4cc2cc` (two-kits line): printed text of `api::create`, reached; E101 is already
    filed in the wallet (`rw-mrgui-card-check-row`).
  - `875441d`: only the refusal's wording changed (the index-`s` share was refused before as `SeedMs1Share`).
- Net: one user-visible wrong answer (E102, one block), the rest missing first refusals or texts. Bump the pin.

## wallet#3: Refresh, Move forward and Send do not check the decoded PSBT; only the move-in does

**Grade:** Low · **Category:** funds · **Status:** Confirmed by reading

**Reviewer write-up** (source: `wallet`)

### 3. Refresh the wait, Move forward and Send do not check the decoded PSBT; only the move-in does

- Severity: **Low** (defence in depth; needs a Core reply that differs from what was asked)
- Status: **SUSPECTED**, from reading. Not reproduced: I found no way to make an honest Core return such a PSBT
  (inputs are fixed with `add_inputs` false, and a sweep subtracts the fee from its one output, so there is no change).

#### Evidence

- The move-in refuses a PSBT that does not spend exactly the set to one output at the cross-checked address:
  `crates/refugium-view/src/action/job.rs:289-296` (`spent_matches && one_output`, else `Outcome::Mismatch`).
- Refresh the wait and Move forward take whatever `sweep` returns: `action/job.rs:192-196`. Send does the same:
  `crates/refugium-view/src/send/build.rs:468-485`. `Built::spent_matches` is computed for all three
  (`send/build.rs:634-640`) and read only by the move-in.
- Step 2 then marks every output with the target wallet's name, without comparing its address to the one mr and Core
  agreed on: `crates/refugium-view/src/action/mod.rs:694`. Send's Review marks the output at `changepos` as change to
  the named wallet without comparing it to the cross-checked change address (`send/mod.rs:337-343`).

#### User impact

The address cross-check (mr against Core) is the wallet's main guard, and after it the wallet trusts Core's
`walletcreatefundedpsbt` to have used that address. If Core ever returned a different output set, step 2 would label
a foreign output "(<target wallet>)" and the holder would sign it. Related open line: `rw-fee-rate-node-binding`
(the paid-rate display trusts the node the same way); this one is about the outputs and inputs, which is not filed.

#### Fix direction

Apply the move-in's check to `sweep` results (inputs equal the set, one output, its address equal to the handed-out
address), and in Send require the non-change output to equal Pay to and Amount (when not "Send everything") and the
change output to equal the cross-checked change address.

**Verifier re-check** (source: `verify-3`)

### wallet#3 — Send / Move forward / Refresh skip the decoded-PSBT check the move-in makes

- Verdict: **CONFIRMED** (by reading; not reproducible with an honest Core). Grade: **Low**. Category: **funds**.
- `crates/refugium-view/src/action/job.rs:289-296` (move-in) requires `b.spent_matches && one_output` at the
  cross-checked address, else `Outcome::Mismatch`. `action/job.rs:192-196` (Refresh, Move forward) and
  `send/build.rs:468-485` (Send) return whatever `fund` built; `spent_matches` (`send/build.rs:634-640`) has exactly
  one reader (`grep -rn spent_matches crates/` -> `action/job.rs:292`). Step 2 marks every output with the target
  wallet's name without comparing the address (`action/mod.rs:694`).
- Why Low: it needs Core to return a PSBT other than the one asked for (`add_inputs` false, fee subtracted from the
  single output). The check that is missing reads `decodepsbt` from the same Core, so it is defence against a bug or
  a mismatched reply, not against a hostile node. The address is printed in the review. Hardening.

## wallet#4: Some mr calls block the UI thread (spawned codec thread joined in place)

**Grade:** Low · **Category:** other · **Status:** Reviewer-confirmed, not re-verified

**Reviewer write-up** (source: `wallet`)

### 4. Some mr calls block the UI thread: a codec thread is spawned, then joined in place

- Severity: **Low** (a frozen window for the length of the call; no wrong value)
- Status: **SUSPECTED**, from reading; not timed.

#### Evidence

- `crates/refugium-view/src/create/register.rs:330-343` `ask_epoch` (`api::first_receivable_epoch`): spawn with
  `STACK_BYTES`, then `.join()`; reached from `ensure_epoch` / `choose_refuge` / the typed tip, which the screen calls.
- `crates/refugium-view/src/create/finish.rs:56-61` `held_inputs` (`api::record_plates`), called directly from the
  event loop at `crates/mr-gui/src/create_round.rs:1137`.
- `crates/refugium-view/src/create/late.rs:29-31` (the default plate source) and
  `crates/refugium-view/src/balance/title.rs:213-217` follow the same pattern.

#### User impact

The stack rule of CLAUDE.md is met (the call has its 64 MiB), but its other half ("blocking or long calls run on worker
threads, off the UI event loop") is not: the window does not repaint or take input until mr returns. On a large card
that can be seconds. The node-job paths (Mint, Check, Receive, Build) do this correctly through `worker::mr_call`.

#### Fix direction

Route these through `worker::mr_call` with a generation check on the result (the same check finding 1 asks for).

---

_Generated by [Claude Code](https://claude.ai/code) on 2026-11-25. Findings were not fixed; each fix needs its own review under this repository's gates._

---

## Addendum: the 2026-11-25 bug hunt compared with the 2026-11-19 bug hunt

_Written 2026-11-26 for the coordinator that holds the 2026-11-19 fix queue. Read-only comparison: nothing here was merged or pushed to a default branch._

_This is the per-repo copy. The full addendum, with every repo's 11-19 table, is appended to `BugHunt-2026-11-25-fable.md` in mnemonic-refugium (report PR #247, branch `claude/project-thread-ly86x4`)._

### Why this exists, and how to use it

Two hunts ran a week apart:

- **2026-11-19** (OpenAI Codex, gpt-6). It covered 7 repos: descriptor-mnemonic (md), mnemonic-engrave (me), mnemonic-key (mk), mnemonic-secret (ms), mnemonic-toolkit (tk), mnemonic-transaction (mt) and seedhammer (sh). The reports are `design/agent-reports/bug-hunt-2026-11-19.md` on each default branch. The keys are `bh-<repo>-<id>`.
- **2026-11-25** (Fable). It covered all 11 repos. Each repo has a `BugHunt-2026-11-25-fable.md` report in an open, add-only PR on branch `claude/project-thread-ly86x4`. The fixes are in a second set of open PRs on branch `claude/project-thread-utm1aa`, one per repo.

Before you run any queued 11-19 item:

1. Look the key up in the per-repo tables below. Each table says where the fix is (the merged PR on the default branch), whether the 11-25 hunt found that bug again or a related one, and what is still left to do.
2. If a row's last column says "nothing", the item is done. Don't redo it.
3. Every 11-25 fix branch starts from the current default branch (checked 2026-11-26: 0 commits behind in all 10 repos). So every 11-19 fix merged so far is already underneath the 11-25 fix PRs, and the 11-25 PRs do not undo any of them.

#### The 11-25 PRs

| Repo | Report PR (11-25 findings) | Fix PR (11-25 fixes) |
|---|---|---|
| descriptor-mnemonic | #75 | #76 |
| mnemonic-engrave | #67 | #68 |
| mnemonic-key | #42 | #43 |
| mnemonic-secret | #47 | #48 |
| mnemonic-toolkit | #226 | #227 |
| mnemonic-transaction | #31 | #32 |
| seedhammer | #28 | #29 |
| mnemonic-refugium | #247 | #248 |
| mnemonic-gui | #57 | #58 |
| refugium-wallet | #228 | #229 |
| rust-miniscript | #1 | none (it has only Info findings) |

All of these PRs were open and unmerged when this addendum was written.

#### How the 11-19 fix status was worked out (and its limits)

- The starting point is the closure record `coordinator/agent-reports/recon-bughunt-1119-closure.md` in mnemonic-refugium (2026-11-24). It maps 125 Critical/Important keys to 58 FIX rows and found 27 of them open and 6 unrouted.
- After that record was written, more PRs merged on 11-24 and 11-25. I matched them to keys by the key names their commit titles cite: md#70, #71, #74; mk#37, #38, #39; ms#41, #42; tk#211, #212, #214, #220; mt#26, #27, #29; me#64; sh#25. With those, **every 11-19 Critical/Important key that had a FIX row is now merged.** What is still open are keys that were graded Minor and filed as FOLLOWUPS lines.
- "Merged" means the PR that names the key is on the default branch. I did not re-run each key's reproduction against the merged code.
- The closure record lists ms "I5" as the stdin-alias bug, but that bug is ms M5 in the source report. Source I5 is "verify calls a Japanese Mnem card v0.1 entr". Both are open FOLLOWUPS lines (see the ms table).

### Summary of the overlap

The 11-25 hunt has 50 distinct findings. Compared with the 11-19 hunt:

- **6 are the same bug as an 11-19 finding.** In every case the 11-19 fix merged, but only in one place: one repo, or Rust and not the Go port. The 11-25 hunt found the same bug somewhere else.
- **5 are related, and I'm not sure whether they count as the same bug** (marked UNCERTAIN).
- **About 39 are new.** That includes all 16 findings from the four repos the 11-19 hunt did not cover: mnemonic-gui, mnemonic-refugium, refugium-wallet and rust-miniscript.
- **None of the 11-19 bugs that are still open was found again on 11-25.**

| 11-25 finding | 11-19 key | Match | 11-19 fix (merged) | Where the bug was still present on 11-25 | 11-25 fix PR (open) |
|---|---|---|---|---|---|
| X7 (md-codec pin before 0.48.6 can mint a card the decoder refuses) | bh-md-C2 | SAME | md#59, released in md-codec 0.48.6/0.48.7 | consumers' md-codec pins (engrave, refugium) | engrave#68 `fc5f7c5`, refugium#248 `f8a0d9b`: both pin descriptor-mnemonic `c8cde23` |
| E5 (engrave's mt-codec pin) | bh-mt-I18 | SAME | mt#21 | engrave's mt-codec pin `eec7910b` | engrave#68 `67c3f1c`: pins mt `9b094e0b` |
| X4 (WIF slot writes a depth-0, zero-chain-code xpub onto cards) | bh-mk-C1 | SAME | mk#30 (mk-cli; not released yet) | toolkit mints these cards; md and the Go port derive from them; GUI and installer pin mk-cli 0.17.0 | tk#227 `59057e10` (refuses a WIF slot in template mode), md#76 `59c158e` (md refuses it). Still to do: release mk-cli and move the GUI/installer pins (gui#58 records that no release exists yet) |
| SH#6 (Go: change list equals receive list) | bh-md-I6 | SAME, Go port | md#64 (Rust) | seedhammer `address/`, `gui/` | seedhammer#29 `c2326a3` |
| SH#4 (Go `mk.Encode` lacks the origin refusals) | bh-mk-I9 (same function as bh-sh-I10) | SAME, Go port | mk#29 (Rust, mk-codec 0.6.0); sh#13 fixed only the network check | seedhammer `mk/encode.go` | seedhammer#29 `19b6075` |
| md#3 (placeholder with no wildcard minted as `/*`) | bh-md-C1 | SAME root (same lexer line, `parse/template.rs:345`) | md#60 fixed only the `md decompose` route | md template lexer (encode/address/descriptor) | md#76 `59c158e` and `6604c88` (bare `@N` refused at mint) |
| toolkit#3 (Word Card parity budget below what is stated) | bh-tk-I6 | UNCERTAIN: same weakness (one wrong word loses the card), different positions (header and checkpoint words today; the stop-sign word on 11-19) | tk#212 (stop-sign recovery) | header and checkpoint words | tk#227 `e6fd50c8`, `573dc14f`: the help and manual now state the budget the decoder really has. The decoder itself is unchanged |
| md#4 (`c:` over a non-key child mints a card md cannot restore) | bh-md-I5 | UNCERTAIN: same class (the encoder accepts what restore refuses); md#62 added the mint-time self-decode, but that check does not type-check | md#62 | md-codec mint check | md#76 `f8b4a67`, `ca48a05`, `5ad5a9b`, `fcefa83` (type rule at mint; address/descriptor refuse invalid miniscript unless `--allow-invalid-miniscript`) |
| SH#3 (Go `md.Decode` accepts four shapes Rust refuses) | bh-md-C2 | UNCERTAIN: one of the four shapes (an override keyed on baseline `@0`) is the card C2 used to mint | md#59 (Rust encoder) | Go decoder | seedhammer#29 `216a8af` |
| mk#2 (`mk verify --from-md1` passes a non-cosigner) | bh-mk-I2, I15 | RELATED: encode got the membership check, verify did not | mk#31 | `mk verify` | mk#43 `015d106` |
| toolkit#6 (`--account` >= 2^31 panics in six commands) | toolkit FOLLOWUP `xpub-search-account-window-2p31-panic` (listed as "previously filed" in the 11-19 tk report) | RELATED: same panic class; the earlier fix covered xpub-search only | tk#214 | bundle, verify-bundle, export-wallet, addresses, restore, convert | tk#227 `2d0057e8` |

Not an 11-19 match, but worth knowing:

- X6 (non-ASCII characters read as codex32 symbols by older ms/mk codec pins) repeats a bug from the **October 31** hunt that was fixed in the codecs. mk#43 `34c69b8` covers mk-cli's own md1 input. The consumer pins are tracked by the 11-25 X6/X8 entries.
- toolkit#7 (legacy `sh(sortedmulti)` defaults to BIP-48 `1'`) sits next to the 11-19 "previously filed" toolkit line `xpub-search-sh-wsh-default-origin-notice`, but it is a different wrapper and a different bug. It is fixed by tk#227 `6c99456c` plus the BIP-defaults follow-ups.
- engrave E3 (`--as md1` accepts a contradictory origin) is the md1 route of the ruling in `FIX_sec_canonical_keeps_xpub_depth` (me#54, 11-23). That ruling was not an 11-19 key. engrave#68 `094979e` fixes it.

### Work that the 11-25 PRs create for later

These items follow from the 11-25 fixes. Check the coordinator's queue against them so nothing is done twice:

- **md-codec 0.49.0 re-pins.** md#76 changes minting (explicit origins on keyed cards, the bare `@N` refusal, the type rule, thresh "any k of n"). After it merges, mnemonic-refugium, mnemonic-engrave (their md-codec pins must stay equal), mnemonic-toolkit, refugium-wallet and the seedhammer port each need a re-pin or a check. engrave#68 and refugium#248 pin `c8cde23` (0.48.7), not 0.49.0.
- **mk-cli release.** The bh-mk-C1 fix (mk#30) is still unreleased. gui#58 and the toolkit installer still pin `mk-cli-v0.17.0` (11-25 X4, G5).
- **seedhammer provenance pins.** seedhammer#29 `dde21fe` re-pins md, mk and mt to what the ports converge to (SH#5). Re-check them after md#76 merges.

### Repos the 11-19 hunt did not cover

mnemonic-gui, mnemonic-refugium, refugium-wallet and rust-miniscript have no 11-19 report, so their 11-25 findings are new by definition. Cross-repo entries that appear in these reports are covered above: X7 in refugium (= bh-md-C2, refugium#248 `f8a0d9b`), and X4 / G5 in gui (= bh-mk-C1; the mk-cli release is still owed).

