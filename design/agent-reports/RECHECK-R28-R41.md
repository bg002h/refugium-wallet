# RECHECK-R28-R41: targeted re-check of the PLAN-R28 and UI-R41 folds at 23d2c43

Scope: the fold of `design/agent-reports/PLAN-R28.md` and `design/agent-reports/UI-R41-review.md`
into `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` (P) and `design/SPEC_ui_refugium_wallet.md` (S),
`git diff 132005f 23d2c43` (branch `claude/project-thread-rcj081`; spec commits 21a66cb and
6cc002b, plan commit 23d2c43). Governing rulings: `ruling-0920.md` (verbatim, items 1 to 6),
plus the 09:20Z confirmation as the brief states it (a Testnet profile binds its chain at
creation and never switches; the R41-N6 P-16 edit is an owner edit).

Nothing was edited and nothing was committed. Line numbers are at 23d2c43.

Counts: **0 Critical, 0 Important, 9 Minor, 7 Nit.**

## Mechanical checks

- **§6.** Parsed by program: **60 phases** (F8 excluded). Every dependency is a phase or an
  external gate: Brian, `§9 item 4`, `§9 item 5`, `mr1 spec change`, and the new `O-10`.
  DFS finds **no cycle**, and every phase is upstream of R4. O-10 appears in exactly S7 and
  R1. S1 is `A0, E3a` and A0 is `—`. The body Depends of S1, S7 and R1 match §6.
- **Vectors.** `python3 -B design/agent-reports/PLAN-R15-revid-vectors.py`: exit 0. The script
  is unchanged since 132005f. All 17 distinct 16-hex ids it prints are present in P. There is
  no `__pycache__` in the tree.
- **Tables.** Column counts match the header in every row of all 38 tables in P and all 34 in
  S. Code spans and `\|` are handled. At 132005f there were 37 and 33, all clean. The new
  tables are §10 PLAN-R28 (2 columns) and §15 R41 (2 columns).
- **Cross-references added by the fold.** All of these resolve: §4.6.3 "Resume" (S:1818),
  §4.6.5 "Resumable" (S:1893), §4.4 "Each cycle" (S:1299), §8 step 6 and its failure row
  (S:2221), §8.2 "Resume" (S:2291) and §4.6.6. FOLLOWUPS commit d2a5def exists, is an
  ancestor of 23d2c43, and adds "no partition table in the unsealed default and
  `-tags refugium` images" to the entry.

## External facts newly added in the diff (raw.githubusercontent.com / crates.io API)

- **async-hwi.** Checked in master `Cargo.toml` (version 0.0.32) and the crates.io 0.0.32
  feature map, which are identical:
  - `default = ["ledger", "specter", "coldcard", "bitbox", "jade", "service"]`;
  - `jade` pulls `reqwest`;
  - `service = ["bitbox", "coldcard", "jade", "ledger", "specter", ...]`;
  - `coldcard = ["dep:coldcard", "regex"]`;
  - 0.0.32 is crates.io's max_version.
  - coldcard 0.13.0's dependencies are aes, base58, bitcoin_hashes, ctr, hidapi, k256, rand
    and log (optional), with no `reqwest`.
  - **Verified.**
- **Bitcoin Core.**
  - `src/rpc/blockchain.cpp`: `signet_challenge` count is 0 at v26.0, v27.0 and v28.0, and 4
    at v29.0.
  - `src/util/chaintype.cpp`: `"testnet4"` is absent at v27.0 and present at v28.0.
  - `src/chainparamsbase.cpp` at v28.0, L20, the `-testnet` help text: "Support for testnet3
    is deprecated and will be removed in an upcoming release" (the spec's quote is a
    substring).
  - **Verified.**
- **cargo-deny.**
  - 0.18.2 `src/cargo-deny/main.rs` L328-332: `if args.ctx.offline` ... "network access
    disabled via --offline flag, disabling advisory database fetching" ...
    `cargs.disable_fetch = true`.
  - 0.19.9 L343-347: the same, with `|| args.ctx.frozen`.
  - main: root `--offline`, "Disables fetching crates, advisory databases, and
    std-replacement-data"; main's `check.rs` has no `disable_fetch`.
  - **Verified.**
- **UNVERIFIED:** the default signet's block-1 hash (P A1). It was not fetched, and P marks
  it so.

## PLAN-R28 findings: status

| Id | Status |
|---|---|
| **I1** | **Resolved as ruled (09:20Z item 1).** O-10 is in S7's Depends (P:2511), R1's (P:2634-2636) and §6 rows S7 and R1 (P:2763, P:2773), with a §6 note that it is an external gate with no incoming edge. S1's Depends reads "A0, E3a (picotool pin); not O-10". S1's pre-release builds (the H0 offline computer, the rehearsals) pass on G-13 alone, "P-6's interim extended to them". S1's Done-when is G-13, and the two-builder hash is "S7's gate, not S1's". S7's Done-when cites G-13a's independence rules, with "G-13's one-machine gate never standing in for them here". A0's "two builders … from day one" now reads "addendum G-13's one-machine gate from day one, and two builders … once Brian names the second builder". §9 O-10 and the P-6 row note the extension. See RC28-M8 for one residual. |
| **I2** | **Resolved; the text is exact.** R4's body: "The offline source archive of addendum G-10a that R1 made is mirrored by every builder; published with the first public release (O-12)". Done-when: "… and the archive is mirrored by every builder; published with the first public release (O-12)." Both contain the ruled string verbatim. R4 "does not decide" O-12. §9 O-12 and the P-8 row are updated. |
| M1 | Resolved. Row P1's Outcome has the R40-M4 clause, with the R41-M7 Condemned text. Row P2 and the Order paragraph have "(a holder: the number printed on their own check sheet, A11)". |
| M2 | Resolved. §0 names 132005f for PLAN-R27 M2 and M6 to M9. The PLAN-R27-M6 row notes the spec fold. See RC28-N3 for 6cc002b. |
| M3 | Resolved as *default*: `signet_challenge` on 29.0 and later, block 1's hash on 26.0 to 28.x, `getblocktemplate` not used, tests on both Core lines. See RC28-M9 for one ambiguity, and the post-fold note on 09:25Z. |
| M4 | Resolved in form: U2's Done-when, U4's sitting next-start text with a test, and U1's crash test on the Sitting configuration through the message-only child. See RC28-M4 for the U4 test's fixture states. |
| M5 | Resolved as ruled (09:20Z item 6). The clause is *pending* P-13, and the interim test is addendum §3's memory scan. |
| M6 | Resolved. A3a takes `default-features = false, features = ["coldcard"]`. A0d's graph check covers `jade` and `reqwest`, with a planted failure. Facts verified. |
| M7 | Resolved. The lints are per crate and per hand-written module, never `[workspace.lints]`. Done-when plants `unwrap()` in both. |
| M8 | Resolved. A0's Delivers says "once Brian decides O-1's licence half, macOS universal2". |
| M9 | Resolved: O-8 is "not asked now", and §6 excludes it. See RC28-N1 for formatting. |
| M10 | Resolved. R1 delivers the archive, `ARCHIVE-SHA256SUMS` and `ATTESTATION-1`, made by the named release builder; signatures are over `ATTESTATION-1` only; checks 1 to 5 and CI's pre-signing rebuild are in Done-when. See RC28-N6 for wording. |
| N1 | Resolved. d2a5def is verified. |
| N2 | Resolved. Facts verified. |
| N3 | Resolved ("`mr-gui`'s `sitting` feature, which enables `mr-codec`'s"). |
| N4 | Resolved: A0 states "Rust 1.92.0" once. |

## UI-R41 findings: status

| Id | Status |
|---|---|
| M1 | Resolved in §10.1 and §5.5 (secret displays), and mirrored in lane U's Done-when. See RC28-M5 for the label's length. |
| M2 | Resolved in the holder bullet, the guide order, the "same rules" sentence (id compared, C3), and A9 holder gate (3) and its test. See RC28-M6. |
| M3 | Resolved in the registry and the Retired paragraph. A9 says the same. |
| M4 | Resolved as confirmed: bound at creation and never switches. The body, the R41 table and P A1 agree. See RC28-M1 and RC28-M2. |
| M5 | Pointers fixed as proposed. See RC28-M3 for the edits made beyond the proposal. |
| M6 | Resolved. See RC28-M3 for the added "provisioning's writes". P S2's no-write test mirrors it. |
| M7 | Resolved in the registry, row P1, the no-downgrade pointer, and A9 with its tests. |
| M8 | Resolved as ruled (09:20Z item 3) in S step 6 and A9, with tests. See RC28-M7. |
| M9 | Resolved: "During or since <…>" in S and A9, with A9's text test. See RC28-N2. |
| N1 | Resolved as ruled ("nothing else but the documented hints: it never says what did or did not happen"). |
| N2 | Resolved in S and A9. |
| N3 | Resolved. Both texts are in row C3. |
| N4 | Mostly resolved: header, holder bullet, §4.6.2 "The paper", and "four" in the R40 intro. See RC28-N7. |
| N5 | Resolved in the S holder bullet and P S4 "Codes and records". |
| N6 | Resolved, and recorded as an owner edit (09:20Z confirmation). |
| N7 | Resolved: D3 cites O-6, and the open-items row says so. |
| N8 | Resolved as ruled (09:20Z item 4): "Passphrase, hidden"; the length and value only after the opt-in, in S §10.1, P U1, lane U and both P-14 rows. |
| Plan-side differences | "With the guide or kit" is gone from every non-history place in P (it remains only in fold rows kept as history). A1's custom signets: PLAN-R28-M3. S4's P7 Exposure cell has "counted from the first session number's issue". A9's wording for M2, M3, M7, M8 and M9 is folded. |

## Agreement between the plan and the spec on the brief's list

| Topic | Verdict |
|---|---|
| Holder flow | **Agree.** The guide comes first, before the precheck, and carries no number. The number is printed on the holder's own check sheet, sent once the creator has typed the precheck entry. It is typed after the read-only precheck and before the first write. The closing report carries the revision id with its check characters, the `KEY_INVALID` value, the dump hash and the closing code, and the id is compared (C3). Both docs mark the guide timing *default* (but see the post-fold note). |
| One-button flow | **Agree.** While in progress, there is one entry: refused together and typed again. Once provisioned, the session's code is accepted from an ordinary image check. See RC28-M7. |
| Condemned texts | **Agree.** For a P1 entry on a condemned CHIPID, the Condemned text. The no-downgrade pointer shows the Retired or Condemned text, never an image check. |
| Exposure question wording | **Agree.** "During or since <…>", window unchanged. |
| Testnet binding | **Agree** on the rule. S has a user text and "chain shown with the profile" that P gives no owner or test (RC28-M2). S's header still says *default* (RC28-M1). |
| P-14 label | **Agree.** "Passphrase, hidden", with the length only after the opt-in. Both carry the display label "Word 3 of 24, hidden" (RC28-M5). |
| P-16 owner edits | **Agree:** P U4 and S2 mirror S §10.3. But S's edits go beyond the owner's word (RC28-M3). |

## Critical

None.

## Important

None.

## Minor

### RC28-M1: S's header still marks the testnet chain *default*, while the body, the R41 table and P say it is ruled

- **Location:** S:195, the header: "the testnet profile's chain (*default*)". Against:
  - S:347, the body bullet, cited to 09:20Z with no *default*;
  - S:3346, the R41 row: "UI brainstorm ruling 2026-10-05 09:20Z, not *default*";
  - S's "Pending" row: "09:20Z decides R41-M4";
  - P:3935 and P:3961: "no *default*".
- **Problem:** 6cc002b updated the body and the R41 table but not the header. A reader
  cannot tell whether the version-dependent mapping is open to change.
- **Scope (flag):** The brief relays the 09:20Z confirmation only as "binds its chain at
  creation and never switches". S and P also treat the mapping itself as ruled: `testnet4`
  on Core 28.0 or newer, else testnet3. 6cc002b also added the user text "Your node is Core
  <v>: this profile uses testnet3, …" with that confirmation. I could not see the
  confirmation's text, so I cannot verify that it covers the mapping and the new copy.
- **Fix:** drop "(*default*)" from the header. Confirm that the confirmation covers the
  mapping and the text. If it does not, mark those *default*.

### RC28-M2: The testnet binding has no rule for a profile created with no node, and S's new text has no plan owner

- **Location:** S:347-354: "`testnet4` when the node it is created against is Core 28.0 or
  newer, otherwise `test`". S:378: "No node at all", a profile state. P A1 (P:1347-1350,
  P:1376-1379).
- **Problems:**
  - S nowhere requires a node to create a profile, and the dashboard has a "No node at all"
    state. For a testnet profile created with no node reachable, the binding is undefined.
    It could be bound to `testnet4`, bound on first connection, or creation could be
    refused.
  - The spec's new pieces are in no plan phase's Delivers or Done-when:
    - "the chain is shown with the profile";
    - the Core 26/27 text "Your node is Core <v>: this profile uses testnet3, which
      Bitcoin Core 28.0 deprecated; testnet4 needs Core 28.0 or newer.";
    - A1 tests only the binding, and U1, which owns profiles and networks, names neither.
- **Fix:**
  - S states the no-node case. For example, a testnet profile is created only against a
    reachable node, or it is bound at its first connection.
  - P A1 or U1 owns the text and the chain label, with a test.

### RC28-M3 (rule flag: ruled verbatim copy): S §10.3 edits the owner's P-16 copy beyond the word given

- **Location:** S:2431-2465. 09:20Z item 5: "edit the verbatim P-16 copy as you proposed:
  fix the pointers, change 'no file outside the sitting drive', and change 'nothing else
  but the documented hints'" (plus the confirmed R41-N6 edit).
- **Beyond R41's proposals:**
  1. A new sentence: "The SeedHammer engraves on its own USB-PD supply, disconnected from
     both computers (§4.4 "Each cycle"), so a crash can interrupt a payload write, never an
     engraving." R41-M5 put this in its problem text, not in its fix.
  2. The closing sentence drops "or an engraving": "both are false after a broadcast, or
     during a payload write". This is a deletion from the owner's copy. It also leaves
     "plates are unaffected" justified only by a payload write, which engraves no plate.
  3. The pointer list adds §4.6.3 "Resume" to R41-M5's "§8 step 6 and §8.2".
  4. "Residual writes" adds "provisioning's writes" to R41-M6's list (payloads, wipe
     payloads, a plan stick's wipe).
- **Assessment:** Items 3 and 4 are arguably pointer and list completions within "as you
  proposed". Items 1 and 2 change what the owner's copy asserts. The R41 table records all
  of them as the owner's edit.
- **Fix:** either get the owner's word for items 1 and 2 (and note 3 and 4), or limit the
  copy to R41's proposed text. Leave the explanation outside the quoted copy, for example in
  the R41 fold row.

### RC28-M4: U4's next-start Done-when tests drive states that no phase records

- **Location:** P U4 (P:2596-2605): "read from the sitting drive's state as S2 and S6 keep
  it … a sitting drive left with a payload write in progress, and one with a plate not shown
  as 'engraving completed', each show the spec's next-start text".
- **Problems:**
  - S2 (P:2137-2144) and S6 (P:2498-2503) keep no such state. S5, the payload writer
    (P:2483-2496), writes no in-progress marker to the sitting drive and is not named.
  - "Engraving completed" is the online app's step-6 mark (S:1315 "step 6 records only
    'engraving completed'"; S:2221). The offline sitting drive does not hold it.
  - So the test fixtures name states the Sitting cannot observe. An implementer either
    invents a marker in S5, or moves the plate half of the guidance to the online app
    (U3, step 6).
- **Fix:**
  - S5 writes a "payload write in progress" record to the sitting drive and clears it, and
    U4 reads that.
  - The "plate not shown as 'engraving completed'" half is shown by the online app at its
    next start (U3/A2 state). Otherwise U4 shows the guidance unconditionally while a
    sitting's work is in progress.

### RC28-M5 (rule flag): The secret-display label "Word 3 of 24, hidden" shows the seed's length by default

- **Location:** S:2351-2353 (§10.1); P lane U Done-when (P:2622-2626).
- **Problem:**
  - 09:20Z item 4 removed the length from the default label: "The length is shown only
    after opt-in". The fold then applies "the same rule" to displays, with the example
    "Word 3 of 24, hidden".
  - "of 24" tells any accessibility client the seed's word count, and so its entropy size,
    without the opt-in.
  - R41-M1 proposed this example before the N8 ruling. Folding both together creates the
    inconsistency.
- **Fix:** "Word 3, hidden" by default, with the count after the opt-in. Or the owner
  confirms that the word count is not a "length" in item 4's sense.

### RC28-M6: A9's holder-report test no longer says which missing line is refused

- **Location:** P:1978-1981: "that a holder's closing report carries the revision id …;
  that a holder's report missing either new line is refused".
- **Problem:**
  - "Either new line" meant the `KEY_INVALID` value and the dump hash. The report now has a
    third item, the revision id (R41-M2).
  - It is not said whether a report without the id is refused and typed again, or compared
    as an empty id and so C3. The two builds differ in whether an omission condemns the
    board.
- **Fix:** "a holder's report missing the revision id, the `KEY_INVALID` value or the dump
  hash is refused" (or state the other choice), with the A9 test.

### RC28-M7: The one-entry rule does not order itself against C3

- **Location:** S:972-979; P A9 (P:1766-1772) and its test (P:1972).
- **Problem:**
  - While in progress, "the closing values, the closing code and that session's code are
    one entry, accepted or refused together (refused, they are typed again)".
  - At the closing check, the id typed beside the values can differ from the registered one
    (row C3). Suppose that happens with the session's code missing or mistyped. One build
    refuses the whole entry and asks for it again, with no verdict. Another records C3
    (condemned).
  - P's test covers only matching values ("the closing values and a matching closing code
    typed with that session's code missing or mistyped are refused as one entry").
  - The existing rule "a closing code that does not match … is refused …, never C3" orders
    the closing code only.
- **Fix:** state the order: for example, the entry is checked for completeness (session
  code present and valid) before any C3 comparison. Add the A9 test.

### RC28-M8 (rule flag): §6's new claim that S4 does not wait for O-10 rests on F9a's unnamed "second builder"

- **Location:**
  - §6 note (P:2785-2790): "it gates S7 and R1 … so H0 and S4 on the critical path do not
    wait for it";
  - F9a Done-when (P:1220): "a second builder reproduces the unsigned image";
  - S4 → S3 → F9a.
- **Problem:**
  - F9a is upstream of S4 and needs "a second builder". Neither F9a nor G-13a (A0, R1, S1,
    S7) says whose.
  - If it is O-10's second builder, S4 waits on O-10, against 09:20Z item 1's reason. If it
    is the fork thread's, the plan does not say so. F9b, upstream of S7, is not affected,
    since S7 depends on O-10 anyway.
- **Fix:** F9a names its builders as the fork thread's, independent of O-10. Or ask the
  owner whether P-6's interim covers F9a's rehearsal fork release. Extending it would widen
  the 09:20Z ruling.

### RC28-M9: A1, signet profiles moving across the Core 29.0 line

- **Location:** P A1 (P:1351-1358): "a signet profile made on such a node and later moved to
  a 29.0 node gaining the challenge then".
- **Problem:** It does not say whether the recorded block-1 hash is compared before the
  challenge is adopted. Read as "adopt whatever challenge the new node reports", a profile
  made on 28.x and pointed at a 29.0 node on another custom signet would silently take that
  signet's challenge. The P-15 test covers neither move, and neither does the reverse (29.0
  to 28.x).
- **Fix:** "… gaining the challenge then, only after its block-1 hash matches the recorded
  one". The profile also keeps the block-1 hash beside the challenge, for a later move back
  to an older node. Add a fixture test.

## Nit

- **RC28-N1.** In §9 item 1 (P:2925-2939), the sub-bullets O-8, O-10 and O-12 are indented
  6 spaces, against 3 for O-1 to O-7. In CommonMark they render nested under O-7.
- **RC28-N2.** A9's exposure-question sentence (P:1827-1830) is garbled: "and asks,
  "During or since <that start>, did the SeedHammer …", so the named session is inside the
  window (…), whether the SeedHammer left the user's sight …". The quote is spliced into
  "asks … whether".
- **RC28-N3.** P's §0 spec row and the PLAN-R28 table say UI-R41 was folded "at 21a66cb".
  The 09:20Z confirmations that P A1 mirrors landed at 6cc002b: the testnet binding "never
  switches", R41-M4 and R41-N6 as ruled, and the Core 26/27 text. §0 should name 6cc002b as
  the spec baseline.
- **RC28-N4.** P's header (P:62-64) now paraphrases 08:15Z as "the number returned, printed
  on the holder's own check sheet, … (the guide reaching the holder earlier …)". 08:15Z's
  verbatim text is "goes back to the holder with the guide or kit before step 1". The new
  wording is 08:35Z's and R40-M1's (*default* at 23d2c43), and the header does not say so.
- **RC28-N5.** S:441-443: "… which goes on the holder's own check sheet (…), printed there
  with its check characters (…) [R41-N4], which the creator sends to the holder once the
  precheck entry is typed". The second "which" could refer to the sheet or the number.
- **RC28-N6.** R1 (P:2637-2639) still says "**Irreversible**: signing the artifacts
  (detached signatures, …)". The fold now makes each detached signature "over
  `ATTESTATION-1` and over nothing else", so detached signatures no longer sign the
  artifacts. Reword to "signing `ATTESTATION-1` and the artifacts' platform signatures".
- **RC28-N7.** R41-N4 is only partly applied. Row P1's user-text cell (S:1186) still cites
  "UI brainstorm rulings 2026-10-05 08:15Z, item 1, and 08:35Z, holder-flow item 1" for "who
  sends the number back printed on the holder's own check sheet". R41-N4 asked that
  "printed" be cited to the R40-M2 fold, and 08:15Z item 1 says "with the guide or kit".

## Findings that would change a rule's meaning, or touch ruled copy (flagged separately)

- **RC28-M3:** S's §10.3 edits to the owner's verbatim P-16 copy go beyond the 09:20Z
  item 5 word (a new sentence, a deleted clause).
- **RC28-M5:** the display label's word count against 09:20Z item 4's "length only after
  opt-in". Either fix needs the owner's reading.
- **RC28-M8:** extending P-6's interim to F9a would widen the 09:20Z item 1 ruling. Naming
  the fork thread's builders would not.
- **RC28-M1 (scope):** whether the 09:20Z confirmation covers the version-based mapping
  and the new Core 26/27 user text, or only "bound at creation, never switches".

## Post-fold note (not counted)

`ruling-0925.md` (UI brainstorm ruling 09:25Z, queued 09:23:10Z) is later than 23d2c43
(committed 09:22:39Z), so it is outside this fold. It will need a fold:

- **Item 1:** keep the block-1 fallback, and make verifying the pinned default-signet
  block-1 hash an A1 Done-when item, checked against a node. P A1 still has it *default* and
  "pinned … from a source A1 names (UNVERIFIED)".
- **Item 2:** confirms the holder's guide-first flow. P and S still mark the guide timing
  *default* (R40-M1).
