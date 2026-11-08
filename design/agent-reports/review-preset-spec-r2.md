r2: 0C/0I/1M/1N

Reviewer: independent adversarial (Sonnet), read-only, head def924e, fold 396c0f4.

Gate: `bash scripts/preset-spec-gate.sh` rc=0, "cites 67, walk texts 4, tests 17, mr rows 12, texts 6, failures 0". `--self-test` rc=0, all 7 mutations caught (walktext, walkblock, test, mrexit, mrkit, mrerr, wording, holder).

Verdict: I-1 and I-2 applied exactly as r1 recommended (diffed r1 report lines 17 and 23 against `git show 396c0f4`), completely (S4:623, PM-3 :200, both PM-10 rows), with no new wrong or undecided point.

I-1 check: box reading is stated once, with the field-value case routed to S4-6 item 4. Walked the r1 scenario (ticked 13,140 wait, classic, switch to Days empties the field): box stays ticked, classic stays, step 3 gate refuses the empty field. Correct. Decaying multisig counts by type (`sln:older`), Secondary heir's Not before is always ticked, Primary heir and Emergency key default waits are ticked: no lock-less refuge is wrongly offered classic. A Multisig with box ticked and a refusing field leaves classic enabled; the gate blocks Mint, so no wrong card.
I-2 check: PT-2 hint lines before notices; notice order seeds, letter, heir unchanged; PM-10 on-screen row now says "above that set's seeds notice". Consistent.

## Minor
- M-1 [396c0f4, r1's exact text] design/SPEC_w14s2_s4_create.md:623 "or its last Decaying multisig changes type": no S4 path editor changes a path's type (type is fixed at "Add this path"; "To change who signs, remove this path and add it again"; S4:187 says a kept path that no longer fits is left to the gate). The event cannot occur; a builder may implement dead code. Fix: delete ", or its last Decaying multisig changes type" leaving "its last such box is unticked or its last such path is removed". Text only.

## Nit
- N-1 [older text, :550] pm_s4_classic_needs_lock still says "removing the last lock" / "no wait, Not before or decay wait" while :623 now speaks of ticked boxes and a Decaying multisig; reword to "unticking the last wait or Not before box" for a test author. Text only.

Fold accounting: 0 C/I from 396c0f4; M-1 from 396c0f4 (r1's own recommended text), N-1 from older text. Controller exact-text fold, no agent.

0 C / 0 I / 1 M / 1 N
