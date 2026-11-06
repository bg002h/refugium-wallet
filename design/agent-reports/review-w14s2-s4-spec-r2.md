**⚠**
r2: 0C/1I/4M/3N

# Review r2, W14S2 S4 spec, fold 98a8108b (Haiku folder, medium, transcribing an Opus analyst-medium architect's texts)

Scope: `git diff aedfb0a3..98a8108b` and the sections it sits in. Not re-run (machine-checked in the brief): the gate. I ran: `mr create` on a 2-of-2 multisig with `older(13140)` (the M3 request shape; exit 0, mr prints "the @0, @1 path ... 13,140 blocks"), so M3's request is accepted by mr. I also ran an emergency-only-Creator probe (see M-2).

## Case tables (decided output per cell)

Warning A (L442-444): equal paths 1,2: path 1 not warned (i=2 later and mutual); path 2 warned naming 1. OK. Three equal 1,2,3: path 1 none; path 2 names 1; path 3 names 1. OK. Secondary (1) then Primary (2): path 1 warned naming 2 (Primary covers it: no Not before, 26,280 <= 65,535); path 2 not warned (secondary's w 65,535 > 26,280). OK. Two equal plus a strict dominator 3: path 1 names 3, path 2 names 1. Decided. The text at L426 still says "earlier": M-1.

M2/M3 (L227, L278-280, L311): offer -> Creator ticked, Multisig chosen; Add -> Multisig, majority, M3 +13,140. Other pill -> that pill's defaults (the M3 wait only for Multisig; stated). Cancel on the first picker removes the refuge; Cancel on a later picker changes nothing. Unticking the Creator -> UNDECIDED for the chosen pill: I-1. Untick-to-others then Warning D warns only: decided.

Mint leads (L668-672): rows 1,2,3 get step-4 texts and n=4; rows 4,5 get the §4.1.1 reason. Decided. Row 5's "unreachable" claim: M-2.

Gate item 10 / letter help: decided for n=17 with and without an emergency key (L515-517); literal printed text: "This card needs 17 seeds, and one card tells at most 16 seeds apart by letter: remove a person at step 2, or remove every emergency key path." (with key) / without the clause (without). OK, wording issues M-3.

Tokens (L636): Bob Heir -> heir1; Dave Co-signer -> cosigner1; Bob ticks Co-signer -> Bob's lowest free cosigner is 2; Bob's first role is now Co-signer, so his token is cosigner2 with values `cosigner2=cosigner:L`, `cosigner2=heir:L`; Dave cosigner1. Matches the code's `lowest_free_number` (create/mod.rs:923) and the test line. Tokens stay unique (same first role -> distinct numbers; different first roles -> distinct names). OK.

Gate item 5 (L498-502): Primary/Secondary heir path whose person is now Creator: the new text. Person who just lost Heir and is not Creator: the old text. Decided. Reachable only by unticking Heir on a row that has Creator (step 2's gate 5 stops Creator+Heir) after the path exists; "Remove this path." is runnable.

## Findings

### I-1 [fold 98a8108b] A chosen pill that the ticks disable is undecided; the fold makes it the common path
Location: L227, L278-282 (S4-5 picker), L292-298 (pill table).
Before the fold the picker opened with no pill chosen, so "disabled until a type pill is chosen" (L282) was enough. Now M2/M3 open with Multisig chosen. Scenario: the holder presses M2, unticks the Creator: no one is ticked, the Multisig pill is disabled ("Tick at least one person.") but still "chosen", so by L282 "Add this path" is enabled and adds a Multisig with zero people (the same for Primary heir chosen, then a second person ticked; or Emergency key chosen, then another ticked). The spec never says whether a chosen pill that becomes disabled stays chosen. An implementer must choose; one choice mints a path with no seat.
Fix (add after L282): "When a change of ticks disables the chosen pill, the pill is no longer chosen, and "Add this path" is disabled with the reason above." Add to `s4_picker_type_gating`: "a chosen pill that a change of ticks disables is unchosen (M2, Creator unticked)".

### M-1 [fold] L426 still defines domination as by "an earlier path i"
The new bullet L442-444 lets a later path i warn path j. L426's definition ("Path j is dominated by an earlier path i") contradicts it, as does "dominated by path i" at L441 read against it. An implementer reading the definition gets the r1 I-1 defect back. Fix: L426 "dominated by an earlier path i" -> "dominated by another path i"; and L441 stands.

### M-2 [pre-existing] I-5's "neither should be reachable" for row 5 depends on an unstated letters rule
L672 relies on S4-8 listing only the person's own seeds. L638 says a person's letters are "the main seed's letter followed by the emergency seed's". A Creator whose only path is an Emergency key path (gate item 9 allows it; item 8 only needs a lock) has no main seat (L527-528 lists a main seed only for a non-emergency path), yet `creator=creator:B,F` names B. I ran the analogue (`mr create`, role lists a seed with no seat): "mr: role creator lists seed F, which no seat of this card uses ...", which is row 5 of today's leads, so row 5 is reachable, and gets only the generic reason. Failure is closed (a refusal), hence Minor. Fix: L638 add "A person with no main seed seat lists only their emergency seed's letter."

### M-3 [fold] Gate item 10's remedy text
"remove a person at step 2" does not say that one removal may not be enough (n=20) and an Executor-only removal does not help; the gate re-fires so it fails closed. Fix: "remove a person who keeps a seed at step 2 (and again if this shows again)". Minor.

### M-4 [fold] Mint-lead row 2 dead end
L670 tells the holder to "Paste each seat's key record from the hardware wallet that holds that seat's own seed". If the holder really made both seeds from one phrase, there is no such wallet, and the lead gives no way out (today's lead had one). Fix: append "If one seed is meant to serve both, make a second seed and pick its letter at step 4." Minor (closed refusal; needs a holder reusing one seed for two persons).

### N-1 [fold] L294 "tick an heir instead" when step 2 has no other heir. Fix: "...tick an heir instead, or add one at step 2."
### N-2 [fold] L544 letter help: "preferably one that serves no other card" is not something a holder can read off the screen; also add "First check that both letters are right." 
### N-3 [fold] No S4-12 test names the Creator-heir variants (pill reason L294, gate item 5 L500-502). Fix: add them to `s4_picker_type_gating` and `s4_refuges_gate_order`.

## Check 4, ungraded design concern
DESIGN QUESTION (not graded I): W84's "can spend alone ... even while you live" sentence goes only with Secondary heir paths (L688). A Primary heir, or a k=1 Multisig/Decaying whose second phase has k=1 with an Heir, plus a Not before, has the same property (spends alone from a fixed date whatever the holder does, and moving coins does not restart a Not before). They get no sentence; Warning B skips them too (it needs "no Not before"). Not a funds loss (mr still prints its epoch move line), so I would leave it unless Brian wants more. Options: (a) leave: the Primary heir info text (L305) already says the heir "can spend alone"; (b) give W84's sentence to every path that "lets an Heir spend alone" (Warning B's predicate, L457-461) and has a Not before, with Primary heirs without one excluded; (c) (b) plus Primary heir with only a wait, which would contradict the Primary heir's purpose. Recommend (a) or (b); it needs Brian's choice.

## Fold accounting
Fold 98a8108b: I-1, M-1, M-3, M-4, N-1, N-2, N-3 (7 of 8). Pre-existing: M-2. All I-1..I-6 of r1 are implemented as the architect's texts; the only defect in the fold's own text is the stale definition at L426, plus the pre-chosen-pill gap it exposes.

C / I / M / N: 0 / 1 / 4 / 3
