r3: 0C/0I/3M/1N

# Review r3 (FINAL) of design/SPEC_preset_multi_role.md at 1bbbaac (Sonnet)

Re-run on 1bbbaac: `scripts/preset-spec-gate.sh` rc 0 "cites 67, walk texts 4, tests 17, mr rows 12, texts 6, failures 0"; `--self-test` rc 0, 10 "caught". Installed mr = 93643997 = mr origin/main (0 commits ahead), so rows run against master.

Origin of findings: none come from the r2 fold commit (1bbbaac, filings only). All four are in the original [author] (Opus, medium) text; none in [fold 396c0f4] or [fold bf6da65].

Extra mr probes I ran (own script, gate's pins, signet one-word seeds), all exit 0 and fail-closed where the spec says the GUI refuses: owner-heir with `cosigner1=cosigner:P` mints (so PT-1/step-1 untick is the only guard, as the spec says); Co-signer set holding the Heir seed with Heir set holding a Key mints; 3of5 Co-signer O + Heir G + other Heir P mints; Heir+Executor with `heir1=executor:heir1` (self) mints (GUI excludes the pill, correct); Executor-only token `helper1` named by `heir1=executor:helper1` mints. The 23-tests count in PM-10 is true (23 tests call set_role/role()/kit_letters). Tests cited in PM-7 exist. The 18 group A ids are all in PM-13 (A5 stays deferred; the other 17 closure lines in FOLLOWUPS point to real text in S4/SPEC_ui).

Case table (preset x roles): Creator+any other role -> item 5 (decided); Co-signer on owner-heir(-tr) -> disabled with PT-1, step 1 switch unticks (decided); Co-signer M,F + Heir G on 2of3-heir/-tr, Co-signer M,F,N + Heir G on 3of5 -> item 9 refuses over the union (decided); Owner letter in either set of an Heir row on owner-heir -> refused (decided); untick/retick Heir -> set cleared, mode kept (decided); untick Executor under a naming Heir -> `executor:` and mr's PM-09 refusal at step 3 (decided, the one unpre-empted refusal; confirmed no other is reachable). No undecided cell found except M-2.

## Minor

M-1 [author] PM-3 "Notices" / PM-4 vs WT-HEIR advice. The item 9 notice stands "under the row's Heir set", but when the offending any-time seeds sit in the row's Co-signer set (the spec's own Example variant: Bob Co-signer M,F + Heir G) the text says "Untick some of them" and the user looking under the Heir set sees only G. Followed literally, unticking G leaves the refusal (M,F remain) and trades it for PT-4. Fails closed, names the seats, "pick another role" also works; needs multi-role plus two Key seats. Fix (design question, not blocking): place the item 9 notice under the first set that holds one of the named seats' seeds, in the order Creator, Co-signer, Heir.

M-2 [author] PM-4 vs PM-3 item 9: a row with Creator and Heir ticked. PM-4 says "any of its sets (its Co-signer set and its Heir set; a row with Creator and Heir ticked is refused by item 5 first)". It does not say whether item 9's amber notice also shows for that row (the Creator's set can hold the Owner letter, so the union with the Creator set would also fail). Two amber notices versus one is an implementer choice; the gate is closed either way. Fix wording, add to PM-4 after "refused by item 5 first": "; item 9 judges only a row's Co-signer and Heir sets and shows no notice for a row that also has Creator ticked."

M-3 [author] PM-8 closing paragraph / PM-2: the one unpre-empted refusal reaches the holder as mr's raw text "mr: `--heir-card` value 1: the executor names no helper role and no executor role without letters (the run declares no helper role and no executor role without letters)" at step 3's path call, with no remedy naming step 2's "How this heir's card is kept". Fails closed, pre-existing (D24-E33 (8)), now reachable by one more route (untick Executor). Filed as follow-up candidate: a step 2 gate item or a lead text for it.

## Nit

N-1 [author] SPEC_ui_refugium_wallet.md:4546 still quotes the old mr text "(the run declares no helper role)", while PM-8 row PM-09 pins mr 93643997's longer text; PE-4 edits that sentence's other words but not the quote. Fix: add to PE-4 "and the quoted mr text reads as row PM-09's".

0 C / 0 I / 3 M / 1 N
