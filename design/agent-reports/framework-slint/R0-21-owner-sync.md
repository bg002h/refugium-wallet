# R0-21 — owner-sync review of SPEC_framework_slint.md draft 23

Reviewer: independent adversarial review (subagent), 2026-10-05.
Target: `git diff -- design/SPEC_framework_slint.md` in /home/claude/refugium-wallet
(draft 22 → draft 23, "post-merge owner sync"). The owner documents are from
`origin/claude/project-thread-rcj081` at 6cc002b: UI spec draft 22 and plan draft 8.
Nothing was edited.

## Sources checked

- **async-hwi 0.0.32** `Cargo.toml`, from the crates.io `.crate` (0.0.32 is crates.io max_version).
  `default = ["ledger","specter","coldcard","bitbox","jade","service"]`. `service`
  enables bitbox, coldcard, jade, ledger and specter (plus tracing, hex and crossbeam).
  `coldcard = ["dep:coldcard","regex"]`. `jade` pulls `reqwest`. **The addendum's G-6a claims are correct.**
- **cargo-deny.** At tag 0.20.0, `main.rs` has a root `--offline` ("Disables fetching
  crates, advisory databases, and std-replacement-data"). `check.rs` has the comment
  "Previously we had a separate check-only flag to disable fetching". At 0.19.9,
  `check.rs` has `disable_fetch`. CHANGELOG 0.20.0 (2026-07-09) cites PR #881, which
  removed deprecated flags. **Caveat:** at 0.19.9 the root `--offline` already existed
  (`KrateContext`, "If used with the `check` subcommand, this disables advisory database
  fetching"). See M5.
- **Bitcoin Core.** `src/rpc/blockchain.cpp` has `signet_challenge` at v29.0 and not at
  v28.0 or v28.2. **That part is correct.** But `src/rpc/mining.cpp` at **v26.0** returns
  `signet_challenge` from `getblocktemplate` on signet (lines 943–944). The
  peer-count and IBD guards are skipped on test chains (`if (!IsTestChain())`, line 704).
  See I1.
- **Microsoft AttachConsole** (MicrosoftDocs/Console-Docs `attachconsole.md`):
  `ATTACH_PARENT_PROCESS` is `(DWORD)-1`. The call fails with ERROR_INVALID_HANDLE if
  the parent has no console. The Remarks say it is "primarily useful to applications
  that were linked with /SUBSYSTEM:WINDOWS … standard handles … will likely be invalid
  on startup until AttachConsole is called. The exception to this is if the
  application is launched with handle inheritance by its parent process." **The
  addendum's citation is correct.** See M1 for how it fits the two-process launcher.
- Merge facts: `git ls-remote` shows PR 3 head 12d81b1 and main a8dd5f2. These match the header.
- G-n, O-n and P-n references: every referenced id is defined (G-1 to G-20 with G-5a,
  G-6a, G-10a, G-13a; O-1 to O-12; P-1 to P-22 with P-13a). **No broken references.**

## Important

### I1. P-15's "signet needs Core 29.0" rests on a false premise and contradicts the owner's UI §4.2. It reads as decided

§10 P-15 has a "Correction (owner sync)" bullet: "Every signet shares one genesis block …
so without the challenge, signets cannot be told apart. The choice: the minimum Core
for signet, custom or default, is 29.0. On Core 26.0 to 28.x the app refuses a signet
node". Fold row 8 also says "Choice: signet needs Core 29.0".

- **Factually wrong premise.** `getblockchaininfo` gains `signet_challenge` only in
  v29.0, but `getblocktemplate {"rules":["segwit","signet"]}` has returned
  `signet_challenge` since well before v26.0 (v26.0 `src/rpc/mining.cpp` L943–944).
  On signet it needs neither peers nor a finished IBD (the guards sit inside
  `if (!IsTestChain())`, L704). Even without that, a profile could bind to block 1's
  hash. So signets can be told apart on 26.0–28.x, and the floor raise is not forced.
- **Contradicts the owner text, which is not marked as a proposal where it is stated.**
  UI §4.2 (draft 22, under the 09:20Z ruling) says: "custom signets are told apart (Core
  29.0 and later report `signet_challenge` there; how an older node's signet is told
  apart is the plan's, A1)". It also says "Mainnet, signet and regtest keep the 26.0
  floor". UI §15's R41 table lists "A1's custom-signet mechanism on nodes before 29.0"
  as a plan-side ask. So the owner has ruled that signet keeps 26.0 and that A1 finds a
  mechanism. The §10 intro and the P-15 "Ruling" line call the correction "a proposal
  again". But the bullet itself says "The choice: … is 29.0". It is written as decided,
  and it raises a node floor that the UI owner (with Brian's 09:20Z ruling) has set.
- **A second factual error in the same bullet:** "Mainnet, `test`, `testnet4` and
  regtest keep the 26.0 minimum". `testnet4` exists only from Core 28.0 (UI §4.2,
  R41-M4, `chaintype.cpp`).
- **Fix:** replace the correction with a proposal to plan A1. On Core 26.0–28.x, read
  `signet_challenge` from `getblocktemplate` with the signet rule (v29.0+ from
  `getblockchaininfo`), with a fixture test on 26.0. Keep signet at the 26.0 floor as UI
  §4.2 rules. Note any limit, such as an `rpcwhitelist` that blocks
  `getblocktemplate`, and give that case's refusal text. Correct "testnet4 … 26.0". Fix
  fold row 8 the same way.

### I2. §3's secret-display handling contradicts UI §10.1 as amended (R41-M1). It is not flagged

UI §10.1 (owner text, R41-M1) says: "A secret display (words or an ms1 string shown,
not typed: the hot child's words, a seed loaded from its plate, §4.6.6) follows the same
rule: its role and a label such as 'Word 3 of 24, hidden' by default, and the words
only after the opt-in."

Draft 23 updated the accessibility row for **fields** only. Its heading is "a secret
field is exposed without its value". The "§10.1 Secret display" row still says "Every
`Text` inside sets `accessible-role: none` explicitly". That takes the display out of
the tree, which the owner rule no longer allows. The test catches a missing *field*
("a secret field is missing from the tree") but not a missing display. An implementer
following §3 would build "Load a seed from its plate" and the hot child's words screen
so that a screen-reader user cannot find them.

**Fix:**
- Extend the accessibility row and the Secret display row to secret displays. By
  default, each display is exposed by role, with a per-word label "Word n of 24,
  hidden" and no value. The words come only after the opt-in.
- Make the test also fail if a secret display is missing from the tree, or its label
  states the word, when the opt-in is off.
- Cite R41-M1.

## Minor

### M1. Windows `--diagnostic` ignores G-4's two-process launcher, and the redirect case is untested
G-5a says "`mr-gui` … first calls `AttachConsole(ATTACH_PARENT_PROCESS)`". But
diagnostics come mostly from the **UI child**, whose parent is the launcher (G-4), not
the shell.
- The child's call works only if the launcher attached first, or if the launcher
  passes valid std handles to the child through handle inheritance (the docs'
  exception). The text should say that both processes do it (launcher first), or that
  the launcher hands the child its stderr.
- For `mr-gui --diagnostic 2> diag.txt` from a terminal, stderr is already valid
  through inheritance. Calling `AttachConsole` anyway is not needed, and on some setups
  it is reported to re-point std handles. Safer: call it only when
  `GetStdHandle(STD_ERROR_HANDLE)` is null or invalid.
- U1's "both cases" should be three: started from a terminal, redirected, and from
  Explorer. Each should be checked for output from the **child**.

### M2. G-13 "never replaces" contradicts the new interim. The owner rulings are cited without the ruling's id
- G-13 still says that G-13 "complements, and never replaces, the plan's two-builder
  check (A0, R1, S1, S7)". But G-13a now says that A0 and the pre-release S1 builds
  "pass on G-13 alone" while O-10 is open. Qualify G-13 ("except G-13a's interim").
- "Owner ruling on P-6" and "owner ruling on P-8" (G-10a, G-13a, O-10, O-12, §10)
  give no ruling id. Elsewhere the documents cite "UI brainstorm ruling 2026-10-05
  09:20Z item n". The UI spec's R41 intro puts "O-10 and S1's builders" and "R4's mirror
  wording" under 09:20Z items 1 and 2. Cite those. The plan's S1 and R4 text does not
  yet carry them, so a reader needs the ruling id to check them.

### M3. P-16's ruling summary understates the owner edits, and G-5a still contradicts one of them
The ruling lists "three owner edits". The UI spec records four:
- R41-M5, R41-M6 and R41-N1;
- R41-N6: the helper note was dropped, and the text now says "the addendum's G-4
  no-write test".

R41-M5 also changed substance as well as pointers: "the SeedHammer engraves on its own
USB-PD supply … so a crash interrupts a payload write, never an engraving". The closing
sentence also drops "or an engraving".

G-5a still says "A crash after a broadcast, or during a sitting's payload write **or
engraving**, needs state-specific guidance". P-16's Reason says "during a payload write
or an engraving". Both contradict the owner's copy.

### M4. Stale "pending" or "asks" markers remain (defect 1's class)
- G-5a: "which no plan step holds today; §10 P-21 asks for it". P-21 was adopted (plan
  A4 writes and clears the record).
- Fold rows for R0-1-completeness C1–C3 ("asked of plan A0d (§10 P-9), pending"),
  R0-1-facts I6 ("… pending") and R0-1-facts I11 ("… pending"). P-9 and P-15 are folded.
  These are historical rows, but they read as current state. At least add "(folded on
  PR 2, see owner sync)".
- §1 "When gate G closes" item 1 (folding P-1 to P-5) is now met and is not marked.

### M5. cargo-deny: the root `--offline` is not new in 0.20.0, and the "pins 0.20.0 or later" floor is unneeded and departs from the plan's adopted text
In 0.19.9 the root `KrateContext` `--offline` already disabled advisory fetching for
`check`. Version 0.20.0 removed only the check-only `--disable-fetch`. So
`cargo deny --offline check` works on 0.19.x and on 0.20.x. The phrase "moved network
control to the root `--offline`" overstates the change. The new "A0 pins cargo-deny
0.20.0 or later" adds a constraint with no reason behind it, and it differs from plan
A0's folded "A0 uses the form its pinned cargo-deny takes".

**Fix:** say that the root `--offline` works on both versions, and drop the version
floor. Also note that a root `--offline` makes cargo's metadata step offline too, which
holds because A0 vendors its dependencies.

### M6. "No off-by-default feature" is attributed to Brian's decision card
O-9, G-6a and P-13a say "Jade is absent from v1, with no off-by-default feature
(Brian, decision card 2026-10-05 03:41Z …)". Brian's card decided "Coldcard only;
Jade deferred". The "simply absent, not behind an off-by-default feature" part is the
**UI brainstorm ruling 2026-10-05 06:36Z**, as plan §9 item 3 states. Credit each part
to its own source.

## Nits

- N1. "Resume's View Secret (UI §4.6.2)". The screen is described in UI §4.6.3
  "Resume". §4.6.2 is the "Where secrets are shown" rule that names it. Cite both.
- N2. The accessibility row gives "Passphrase, hidden" as *the* label. The UI says "a
  label such as", and the row covers word and ms1 entry fields too. Say "a non-secret
  label naming the field, e.g. 'Passphrase, hidden'".
- N3. P-1: "one Nix flake that cross-builds Linux and Windows". The Linux builds are
  Nix-native, not cross-built ("builds Linux natively and cross-builds Windows").
- N4. O-8: "UI D1 and plans A0 and R1" should read "UI D1 and the plan's A0 and R1".
- N5. G-6a, O-9: "folded on PR 2" for P-13a. Both owners say no text changed, because
  their documents already said so ("already settled"). Also, P-7's proposed
  description of `ATTESTATION-1` leaves out the release tag that G-10a puts in it.

## Results by requested check

1. **Sources.** async-hwi, the AttachConsole docs, and signet_challenge being v29.0-only in
   `getblockchaininfo` are correct. The cargo-deny claim is right in substance, but the
   history is imprecise (M5). The signet conclusion does not follow (I1).
2. **Consistency with the owner documents.** Two contradictions are not marked as
   proposals: I1 (signet floor) and I2 (secret displays). Smaller drift: M2, M3.
3. **Jade and pending markers.** No live Jade text is left. The remaining Jade lines
   are historical fold rows (as in the UI's own §15), plus the Flatpak note, which is
   marked moot. Stale pending or asks markers remain (M4).
4. **Brian's decisions shown as made.** The Core 29.0 signet floor is presented as a
   "choice" against an owner ruling, and it is not the addendum's to set (I1). The
   no-feature ruling is misattributed (M6).
5. **References.** None broken.

0C/2I/6M/5N
