# RECHECK2-minors: re-check of the RECHECK-R28-R41 fold at d376ce1

Scope: `git diff 7abf801 d376ce1` over `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` (P),
`design/SPEC_ui_refugium_wallet.md` (S) and `design/FOLLOWUPS.md` (commit 59cf9f7 is in the
range). Against `RECHECK-R28-R41.md` and the rulings `ruling-0925.md` and `ruling-0930.md`.
Nothing was edited or committed.

Counts: **0 Critical, 0 Important, 4 Minor, 8 Nit.** No Critical or Important finding.

## Mechanical checks

- P section 6 parsed by program: **60 phases**, no cycle. Externals are Brian, section 9 items
  4 and 5, `mr1 spec change`, `M0e or fallback` and `O-10`. O-10 appears only in F9b, S7 and R1.
  S4, H0, S1 and F9a have no O-10 upstream. Every phase is upstream of R4 (M0e only by the
  "or fallback" spelling). The body Depends of F9b (P:1260), S7 and R1 match section 6.
- `python3 -B design/agent-reports/PLAN-R15-revid-vectors.py`: exit 0. No `__pycache__` in the tree.
- Tables: every row matches its header's column count in all 39 tables of P and all 35 of S
  (code spans and `\|` handled). The new tables are the P and S "Re-check R28/R41" fold tables
  (2 columns).

## RECHECK findings

| Id | Status |
|---|---|
| RC28-M1 | Resolved in form: S:195 "(*default*)" dropped, fold row says so. The 09:20Z confirmation of the mapping and the Core 26/27 text is not in `ruling-0920.md` or the two rulings given, so its basis is outside what I could see (RC2-N1). |
| RC28-M2 | Resolved in S (4.2, bound at first successful connection, *default*) and P A1 (rule, label and testnet3 text owned, fixture tests). See RC2-M2 for the U1 hand-off. |
| RC28-M3 | Resolved by 09:30Z item 1: the PD-supply sentence is marked a device claim, R2 has a row, and the put-back of "or an engraving" is in S 10.3 and R2's Done-when. |
| RC28-M4 | Partly resolved. S5 now writes and clears the payload-write record, with a test, and U4 reads it. The plate half moved to U3. See RC2-M3. |
| RC28-M5 | Resolved by 09:30Z item 2 ("Word 3, hidden", count only after opt-in) in S 10.1 and lane U. No "of 24" remains. |
| RC28-M6 | Resolved in S (holder bullet) and P A9 (gate and test): a report missing the revision id, the `KEY_INVALID` value or the dump hash is refused, typed again, recorded nothing. |
| RC28-M7 | Partly resolved. The session-code ordering is stated, with an A9 test. See RC2-M1. |
| RC28-M8 | Resolved. F9a passes on G-13 alone, F9b has O-10 in body and section 6, the section 6 note and section 9 O-10 name both. See RC2-N4 and RC2-N5. |
| RC28-M9 | Resolved. A1 adopts the challenge only after the block-1 hash matches, keeps the hash on every line, compares an older node by it, and has three move fixtures. |
| RC28-N1 | Resolved (3-space sub-bullets for O-8, O-10, O-12). |
| RC28-N2 | Resolved (readable; the quote is no longer spliced). |
| RC28-N3 | Partly: section 0 names 6cc002b. See RC2-N2. |
| RC28-N4 | Resolved in substance. See RC2-N6 for the header's sentence. |
| RC28-N5 | Resolved (S:451-452). |
| RC28-N6 | Resolved (R1: signing `ATTESTATION-1` and the platform signatures). |
| RC28-N7 | Resolved (row P1 user text cites "printed there by the R40-M2 fold"). |

## Ruling items

| Item | Status |
|---|---|
| 09:25Z 1: keep the block-1 fallback, verify the pinned hash in A1 | Resolved. A1 keeps the fallback, no longer *default*. A1's Done-when checks the pin against a default-signet node, with the node version and date recorded; UNVERIFIED until then. See RC2-N7. |
| 09:25Z 2: guide first, no number, number on the holder's own sheet after the precheck entry | Resolved in S (4.4 holder bullet, cited), P header, A7, A9 gate (2), A11, S4. The *default* mark is gone from live text. Remaining "*default*" mentions are fold-history rows (RC2-N5). |
| 09:30Z 1: PD-supply claim, R2 row, put-back | Resolved (see RC28-M3). The quoted put-back sentence in R2 matches S's closing sentence. |
| 09:30Z 2: "Word 3, hidden" | Resolved. |
| 09:30Z 3: F9a on G-13 alone, copy to the fork thread | Resolved in P (F9a, F9b, section 6, section 9) and FOLLOWUPS. The fork-side copy is asserted (5f5ce5d, PR 12) and not checkable here. See RC2-N3. |

## Minor

### RC2-M1: the one-entry rule still does not order a differing revision id against a mismatched closing code

- **Location:** S:983-989 (step 6); S:658-660 and row C3 (S:1211); P A9 (P:1801-1805) and its
  test (P:2009).
- **Problem:**
  - The fold says an entry with the session's code missing or mistyped is refused before any
    verdict, "except that a revision id differing from the registered one is row C3 whether or
    not the session's code is there".
  - The standing rule says that for a CHIPID in progress a closing code that does not match is
    "refused and typed again, never accepted, and is not row C3" (S:658; C3 row).
  - An entry with a differing revision id and a mismatched closing code is covered by both and
    they disagree. The A9 test covers a matching closing code only.
- **Fix:** state the order of the three checks (session code present, closing code matches,
  revision id equal). Add the A9 test for a differing id with a mismatched closing code.

### RC2-M2: A1 owns the testnet chain label and the testnet3 text, and U1 renders them, with no edge or test

- **Location:** P A1 (P:1368-1370, "which U1 renders"); U1 (P:2604-2625); section 6 row U1
  (G, A5, A8, M0f).
- **Problem:** U1 does not depend on A1, and U1 names neither the label nor the text. A1 is a
  library phase, so its "text verbatim" test cannot show what the user sees.
- **Fix:** put A1 in U1's Depends and add a U1 Done-when line for the label and the Core 26/27
  text. Or state that A1 owns only the strings and chain state, not the display.

### RC2-M3: U3's plate guidance reads a mark no phase records

- **Location:** P U3 (P:2635-2641): "a plate not marked 'engraving completed' (A2's state; the
  mark is the online app's, UI section 8 step 6)". Section 6 row U3 has no A2 edge of its own.
- **Problem:** A2's Delivers (P:1417-1430) lists no engraving-completed mark, and no other
  phase records it. This is the RC28-M4 problem moved from the Sitting to the online app:
  an implementer must invent the state.
- **Fix:** add the per-plate "engraving completed" mark to A2's Delivers and Done-when, or to
  A9 or U3, with a persistence test.

### RC2-M4: U4's second test state is undefined

- **Location:** P U4 (P:2649-2655): "one with a sitting's work in progress and no such record".
- **Problem:** the plan does not say what S2 and S6 write that shows "a sitting's work in
  progress". The fixture can be built several ways, and the guidance fires "whenever the drive
  shows work in progress".
- **Fix:** name the on-drive state, for example S2's resume file with an open step.

## Nit

- **RC2-N1.** The basis of RC28-M1's drop of *default* is a 09:20Z confirmation of the
  testnet mapping and Core 26/27 text that I cannot see in any ruling file given (RC28-M1 asked
  for exactly that confirmation). Not a defect if the owner said so.
- **RC2-N2.** P:3997 (PLAN-R28 intro) still says UI-R41 "folded spec-side at 21a66cb"; RC28-N3
  named both that table and section 0. Section 0 is fixed.
- **RC2-N3.** The P fold row RC28-M8 (P:4050) says the fork thread's F-703 entry "is to match
  ... not edited here", while FOLLOWUPS says "F-703 updated at mnemonic-engrave 5f5ce5d, PR 12".
  Make the two agree, and the commit is unverified from this repo.
- **RC2-N4.** The P-6 row (P:3973) and PLAN-R28-I1 row (P:4006) record the interim extended to
  S1 only; the 09:30Z extension to F9a is in section 6, section 9 and the F9a row but not in the
  P-6 row.
- **RC2-N5.** P:4022 still reads "R40-M1, *default* in the spec" (fold history, now stale
  beside the 09:25Z row), and S:3318 says the guide's timing is *default*. Both are history
  rows; a "since confirmed 09:25Z" note would avoid misreading.
- **RC2-N6.** The P header sentence (P:61-67) is a long nested parenthetical that ends with a
  dangling "RC28-N4; before the holder's provisioning writes)".
- **RC2-N7.** A1's Done-when needs a default-signet node to check the pinned hash; neither A1's
  Depends nor section 9 names one. The same step would show whether the pin is right before it
  ships.
- **RC2-N8.** P section 0's spec row cites the spec-side fold as (section 10 "Re-check
  R28/R41"); in the spec it is section 15 (S:3382). Section 10 is the plan's own fold section.
