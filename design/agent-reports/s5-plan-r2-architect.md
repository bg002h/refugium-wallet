architect s5-plan-r2: 2 answered; 0 prior rulings changed

# Architect: S5 plan r2 Importants (I-1, I-2)

Worktree /scratch/cache/w14s2-s5-plan, branch plan/w14s2-s5, head 1ae4a5f (read-only; only this
report written). Sources: design/agent-reports/review-w14s2-s5-plan-r2.md, design/PLAN_w14s2_s5.md,
design/SPEC_w14s2_s5_seeds.md, design/PLAN_w14s2_s5-coverage.tsv, mr-codec at pin 93643997.
Path fix: the Create network constant is `crates/refugium-view/src/create/run.rs:17`
(`pub const NETWORK: Network = Network::Signet;`), not `crates/mr-gui/...` as the question and r2 say.

## Q1 (r2 I-1): the record command's networks, source and signature

**Answer.** The spec decides it, so I follow the spec. The record command covers all four mr
networks through one new pure item in `crates/refugium-view/src/create/mod.rs`:
`pub fn record_command(seat: usize, letter: char, net: mr_codec::api::Network) -> String`.
`<c>` = `net.coin_type()`, `<net>` = `mainnet` for `Main`, else `net.as_str()`. The card's network
is `run::NETWORK`, the network Create mints on. It is always Signet today, so on a real card the line
always reads `signet` and coin 1. The row tests Main, Signet, Testnet and Regtest by calling the item
directly, then checks that the model's seat blocks use Signet. No `Node` or profile is read.

**Why.** Spec S5-7 L306-308: "`<net>` is the card's network in mnemonic's spelling: `mainnet` for
mr's `main`, else `signet`, `testnet` or `regtest` as mr spells them. `<c>` is the coin type: 0 on
mainnet, 1 on the others". "The card's network" is the network mr mints the card on, i.e. the value
`run.rs:185` passes (`api.create(req, NETWORK, &mut io)`), not the node's
(`refugium_node::node::Network` has no Main). The spec's own S5-12 row (L584) requires "a signet card
and a mainnet card", and Create can only make a signet card. So a model-only row cannot reach mainnet.
A pure item taking mr's `Network` is the only way to meet the row without inventing a mainnet Create.
mr-codec has exactly the needed API (network.rs at 93643997: `enum Network {Main, Signet, Testnet,
Regtest}`, `coin_type()` 0/1, `as_str()` "main"/"signet"/"testnet"/"regtest"). `seat_letter` already
returns `Option<char>` (mod.rs:2037), so the item takes `char`. The reviewer's proposal matches. I
add the exact expected strings, the RED order and two mutants. Two traps for the implementer. First,
the test file already imports `refugium_node::node::Network` (create_menu.rs:15), so the row must
write `mr_api::Network::…` (alias at create_menu.rs:1669). Second, `seat_blocks` has 13 callers
across 4 files, so if it called the stub at RED, existing tests would newly fail.

**Ran.** Ran in a scratch folder with mnemonic 0.106.0, using the plan's literal strings (Edit 2) on
seed "bacon" x23 + "voice":
main seat 0 → `[4fcfb6de/270028h/0h/0h]xpub6CjVc7rY…ZzgD4o` (= S5-C09); signet seat 2 →
`[4fcfb6de/270028h/1h/2h]tpubDD17qLHG9tqnRhyh…FgVP1` (prefix = S5-C08); the testnet and regtest
substitutions print the same, rc 0 each. Spec gate `scripts/s5-spec-gate.sh`: failures 0
(`ok cmd-row S5-C06`, `ok cmd-row S5-C09`).

**Changes.** Plan Edits 2 and 3 (Appendix A). No change to the spec or the coverage TSV: TSV L57
already maps S5-7 to `s5_record_command`. Fold needed (Haiku-transcribable).
**RED row.** `s5_record_command` stays in G5 with no new row. RED output: the row panics
`not implemented` (from the `record_command` stub, the first call in the row), and `red G5` still
expects 4 of 4 failed.

## Q2 (r2 I-2): `s5p_sorted_mint` expected output

**Answer.** I replace the reviewer's fix. Its first half is right: the S5-M01 template line on stdout,
no addresses. I also accept its point that `mr_run` returns stderr only. Its second half is wrong.
`wsh(multi(2,@0,@1,@2))` is S5-M02's template for the *sole-path* refuge written unsorted, which the
GUI never sends. The plan's leg is "the same refuge with a second path", and its template is not that
string. The replacement extends `mr_run` to also return stdout. The sole-path leg asserts the exact
S5-M01 line. The second-path and wait legs assert `multi(` present, no `sortedmulti(`, and exit 0.

**Why.** Spec rows S5-M01 (L362-374) and S5-M02 (L376-387) assert only the template line (and the
refuge line for M01); S5 prints no address. `mr_run` (create_menu.rs:1926) returns
`(o.code(), o.stderr())`. `Outcome::stdout()` exists at the pin (api.rs:56). The template line is a
stdout `Report::line` (app/create.rs:1788 `"template, in the stored numbering: {stored_text}"`;
common.rs:723 pushes to `out`). `mr_run` has 3 callers (L2037, L2159, L2173). RECORDS hold records
for bacon, gas and slice (15 each), so the S5-M01 seats mint in-process. Spec gate run: `ok row S5-M01`,
`ok row S5-M02`, `ok row S5-M02b`, failures 0. The wait leg's mint must exit 0 because S5-M02b shows
mr exits 1 on a sorted unit with a wait. That kills the plan's mutant ("sorted template kept after a
lock is added").

**Changes.** Plan Edit 1. Fold needed. **RED row:** `s5p_sorted_mint` stays in G3. Its RED reason
is unchanged (L166: "fail at their first assertion …"): today's GUI sends `multi`, so the
stdout-line assertion fails with `assertion failed`. The `mr_run` change belongs to the RED commit,
and its 3 callers still pass.

## FOLLOWUPS (r2's 3 Minors, 2 Nits; owning phase S5 build)
Five entries, `s5-plan-r2-m1..m3`, `s5-plan-r2-n1..n2`, appended verbatim by Edit 4. I grade
none of them up. N-2 duplicates `s5-plan-r1-n1` and is filed as such.

## Dry run
I applied Appendix A with `apply-architect-appendix.py --dry-run` and then for real, on a
`git archive` copy (scratchpad `final/`). Results are under "Gate on the applied copy" below.

## Appendix A: ordered edits

### Edit 1: design/PLAN_w14s2_s5.md
~~~~text
- `s5p_sorted_mint`. The sorted refuge mints through `api::create` with the sorted template
  (row S5-M01 shape: mr keeps the GUI's template, the addresses equal the S5-M01 values); the same
  refuge with a second path is the unsorted card (row S5-M02); a sorted refuge given a wait is
  never requested (row S5-M02b: mr refuses it, so the GUI must have unsorted it). Mutant: the sorted
  template kept after a lock is added.
~~~~
~~~~text
- `s5p_sorted_mint`. Row S5-M01's card in the model: seeds with letters B, G and M (test words
  bacon, gas and slice), one refuge "Joint" whose only path is a 2-of-3 Multisig with no lock. It
  mints in-process through the helper `mr_run` (create_menu.rs:1926, `hot` false), which this row's
  RED commit extends to return `(code, stderr, stdout)`, stdout from `o.stdout()` (its three callers
  take `(code, err, _)`): exit 0 and a stdout line equal to
  `template, in the stored numbering: wsh(sortedmulti(2,@0,@1,@2))` (row S5-M01's `out` line; S5
  prints no address, so the row asserts none). The same refuge with a second Multisig path of two of its seats is the unsorted card: exit
  0, and the stdout line starting `template, in the stored numbering: ` holds `multi(` and no
  `sortedmulti(` (if mr refuses it, STOP). The sole-path refuge given a wait is never requested
  sorted (row S5-M02b: mr refuses a sorted unit with a wait): the model's template holds no
  `sortedmulti(`, and its mint exits 0. Mutant: the sorted template kept after a lock is added.
~~~~

### Edit 2: design/PLAN_w14s2_s5.md
~~~~text
- `s5_record_command`. The record command (S5-7's single line, verbatim) per seat with `<i>`, `<L>`,
  `<c>`, `<net>` put in: a signet card (coin 1, `signet`), a mainnet card (coin 0, `mainnet`), and
  plan legs a testnet card and a regtest card (coin 1; `testnet`, `regtest`; s5-spec-r3-m4); the
~~~~
~~~~text
- `s5_record_command`. The record command (S5-7's single line, verbatim) with `<i>`, `<L>`, `<c>`,
  `<net>` put in is built by one new pure item in `crates/refugium-view/src/create/mod.rs`,
  `pub fn record_command(seat: usize, letter: char, net: mr_codec::api::Network) -> String`: `<i>` is
  `seat`, `<L>` is `letter`, `<c>` is `net.coin_type()` (0 for `Main`, 1 for the others), `<net>` is
  `mainnet` for `Main`, else `net.as_str()` (`signet`, `testnet`, `regtest`). The card's network is
  the one Create mints on, `run::NETWORK` (`crates/refugium-view/src/create/run.rs:17`, always
  Signet today), so on a real card `<net>` is always `signet` and `<c>` 1; no `Node` or profile is
  read. The row first calls the item directly (write `mr_api::Network::…`: the file already imports
  `refugium_node::node::Network`), so at RED it panics "not implemented" from the item's stub; the
  RED commit stubs the item and `seat_blocks` does not call it before the GREEN. A mainnet card:
  `record_command(0, 'B', mr_api::Network::Main)` equals exactly
  `[ "$(wc -w < seed-B.txt)" -eq 24 ] && mnemonic convert --from phrase=- --to fingerprint,xpub --path "m/270028'/0'/0'" --network mainnet < seed-B.txt | awk '/^fingerprint:/{f=$2} /^xpub:/{x=$2} END{if(f==""||x==""){exit 1}; print "[" f "/270028h/0h/0h]" x}'`;
  a signet card: `record_command(2, 'G', mr_api::Network::Signet)` equals exactly
  `[ "$(wc -w < seed-G.txt)" -eq 24 ] && mnemonic convert --from phrase=- --to fingerprint,xpub --path "m/270028'/1'/2'" --network signet < seed-G.txt | awk '/^fingerprint:/{f=$2} /^xpub:/{x=$2} END{if(f==""||x==""){exit 1}; print "[" f "/270028h/1h/2h]" x}'`;
  plan legs (s5-spec-r3-m4) a testnet card and a regtest card: `record_command(2, 'G',
  mr_api::Network::Testnet)` and `(…, Regtest)` equal the signet string with `--network signet`
  replaced by `--network testnet` and `--network regtest`. Then on a Build-my-own card at step 4,
  each seat's record command equals `record_command(<seat>, <its letter>, mr_api::Network::Signet)`; the
~~~~

### Edit 3: design/PLAN_w14s2_s5.md
~~~~text
  network, or the signer line per seat; the record command and signer line on every entry's step 4.
~~~~
~~~~text
  network, or the signer line per seat; the record command and signer line on every entry's step 4;
  `main` for `Main` (mr's spelling, which `mnemonic` refuses); the seat blocks built for
  `Network::Main`; `<i>` always 0.
~~~~

### Edit 4: design/FOLLOWUPS.md append at end of file
~~~~text

## s5-plan-r2-m1

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r2.md M-1 (fix text there)
- Owed: The RED proof writes `red-<id>-all.txt` to the worktree root and nothing keeps it out of the commit; write it outside the repo, e.g. under the build-out dir.

## s5-plan-r2-m2

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r2.md M-2
- Owed: S1 says Letters and key fields still key on person and emergency-or-not while `SeedId` (derived Eq/Hash) gains a kind; the mechanism (hand-written equality or a pair key) is unstated, and a derived Eq can silently drop a letter when the path-based kind changes, which the same-pass-count proof may not exercise.

## s5-plan-r2-m3

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r2.md M-3 (fix text there)
- Owed: The gate's `red` mode checks "0 passed, n failed" but not the failure reason; add each RED row's panic line to the pasted RED proof.

## s5-plan-r2-n1

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r2.md N-1
- Owed: Coldcard EDGE "Mk5" sharing the 6.6.1X build is not confirmed in sources found; the signer line is Brian's exact text and stays; recheck when Coinkite documents Mk5.

## s5-plan-r2-n2

- Tier: S5 (mr-gui Create step 4)
- Status: deferred-minor
- Owning phase: S5 build
- Source: design/agent-reports/review-w14s2-s5-plan-r2.md N-2
- Owed: Plan "Who builds it" still says "off `/tmp`"; same item as s5-plan-r1-n1 and closes with it.
~~~~

## Gate on the applied copy
`apply-architect-appendix.py --dry-run`: "4 edits would apply, 0 prose" (rc 0); real apply on the
`git archive HEAD` copy: "4 edits applied". The plan checker (`PLAN=… SPEC=… COV=… FOLLOWUPS=…
python3 -I scripts/plan-w14s2-s5-check.py`, gate part 1) gives `RESULT: 0 failure(s)` on the applied
copy, and its output is identical to the unmodified worktree's. Spec gate (part 2) on the worktree:
failures 0. The spec is not edited, so I did not re-run it on the copy. Gate part 3 (red proofs) and
the cargo parts were not run: no code exists yet. Fold check: `cmp` each touched file against the
scratchpad copy final/design/{PLAN_w14s2_s5.md,FOLLOWUPS.md}.

## Essential files
- design/PLAN_w14s2_s5.md:166 (RED reasons), 266-270 (Edit 1), 301-308 (Edits 2-3)
- design/SPEC_w14s2_s5_seeds.md:301-317 (S5-7), 362-399 (S5-M01, M02, M02b), 584 (row)
- crates/refugium-view/src/create/run.rs:17, 185; crates/refugium-view/src/create/mod.rs:2037, 2897-2935
- crates/refugium-view/tests/create_menu.rs:15, 1669, 1922-1957 (mr_run), 2037, 2159, 2173
- mr-codec@93643997 crates/mr-codec/src/network.rs:10-60; api.rs:39-80; app/create.rs:1778-1790

C 0 / I 0 / M 0 / N 0 (new from this report; r2's 0C/2I/3M/2N answered: 2 I resolved by Edits 1-3, 3M+2N filed by Edit 4)
