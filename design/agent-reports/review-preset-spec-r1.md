**⚠** r1: 0C/2I/4M/1N

# Review r1: SPEC_preset_multi_role.md (head bf6da65)

Reviewer: independent adversarial (Opus). Read-only worktree /scratch/cache/wt-rw-preset-spec.

## Findings (appended as found)

### I-1 [fold bf6da65] A2's "has a wait" is undecided: a units switch or a cleared field can silently drop a chosen classic to none

- Location: design/SPEC_w14s2_s4_create.md:623 ("On a refuge none of whose spending paths has a wait, a Not before or a decay wait, classic is disabled ...; when classic is chosen and the refuge's last lock goes, the pill becomes none, a step 3 change"), folded from §PM-13 A2 (design/SPEC_preset_multi_role.md:607-610); test row pm_s4_classic_needs_lock (§PM-10, :550).
- Gap: S4's waits are a checkbox plus a field (S4:343-352). The text does not say whether a path "has a wait" while its box is ticked or only while its field holds an accepted value. S4 already has a value-based precedent next door ("A wait or Not before field that is empty or refuses is left out, as if its box were unticked", S4:386), so a literal builder can take the value reading. Then:
  - Build my own, Advanced, a refuge whose one lock is a Multisig path with "Wait after each deposit" ticked at 13,140 blocks; Slot table classic chosen.
  - The holder switches "Waits counted in" to Days. S4:345-346: "Switching empties every wait field of the path". The refuge's last lock "goes", so the pill becomes none (a step 3 change).
  - The holder types the days. Classic stays none, because nothing re-chooses it. The holder then mints a `slots none` refuge after choosing classic. The same happens when the field is cleared to retype it.
  Under the box reading none of this happens, and the field's own refusal (S4-6 gate item 4) blocks step 3 until it is filled. A Sonnet build has to pick one reading. That is an implementer-must-choose gap, and one reading gives a card the holder did not choose.
- Fix (design question; text only, nothing to run). Recommended (box reading). In S4:623 replace "On a refuge none of whose spending paths has a wait, a Not before or a decay wait, classic is disabled" with "On a refuge none of whose spending paths is a Decaying multisig or has its "Wait after each deposit" or "Not before" box ticked (whatever its field holds: an empty or refusing field is refused by step 3's gate, S4-6 item 4), classic is disabled". In the same sentence replace "when classic is chosen and the refuge's last lock goes" with "when classic is chosen and the refuge's last such box is unticked, its last such path is removed, or its last Decaying multisig changes type". In §PM-10 row pm_s4_classic_needs_lock, after "removing the last lock makes the pill none and counts as a step 3 change", add "; switching Waits counted in, or emptying the wait field, keeps classic".

### I-2 [author] Under one set, the order of PT-2's hint lines and the gate notices is undecided

- Location: design/SPEC_preset_multi_role.md:114-120 (PT-2: "a hint-role line under that set, one line per disabled letter in letter order") and :197-201 (Notices: "item 6 under the set it names; item 8 under the set that holds <L>; item 9 under the row's Heir set ... Under one set they stand in the order seeds, letter, heir").
- Gap: both kinds of line stand "under that set", and the spec orders the notices among themselves but not against the PT-2 lines. Example: Bob is Co-signer M and Heir with an empty Heir set. His Heir set shows PT-2 ("Seed M is already in Bob's kit (Co-signer): each role keeps its own seed.", hint role, not selectable) and item 6's notice (PT-4, amber, selectable). Either order is a valid build, and mr-gui's pm_step2_multi_role_on_screen (§PM-10) cannot pin a layout the spec leaves open. This is layout only; no card changes.
- Fix (design question, layout; text only, nothing to run). Recommended: at the end of :197-201, after "Under one set they stand in the order seeds, letter, heir.", add "A set's PT-2 hint lines stand directly under its ticks, before its notices." In §PM-10 row pm_step2_multi_role_on_screen, after "a disabled letter's hint line", add " above that set's seeds notice".

## Minors and Nits

- M-1 [author] :171-172, item 4 "Only one person can be the Creator: pick another role for <row title>." gives checkbox advice that does not clear it. Bob has Creator ticked as the second Creator and follows it by ticking Heir. Creator stays ticked, so item 4 (ordered before 5) still fires, unchanged. It fails closed and the text is ruled "unchanged" (Build my own's S4:166 has the same flaw), so the wording review should read "untick Creator for <row title>". Conditions: a second Creator tick, then following the advice literally.
- M-2 [author] :176-179, item 6's one-set text "Tick the seeds <row title> keeps, or remove them." also reaches a Co-signer+Executor or Heir+Executor row (one set, two roles). Following "remove them" removes the Executor too. An heir whose mode named that row then sends `executor:` and gets PM-09's mr refusal at step 3. It fails closed. Fix: choose item 6's text by ticked-role count, as item 8 does ("A row with two or more ticked roles, Executor included: PT-4"). Conditions: an Executor tick on the row, an empty set, and another heir naming the row.
- M-3 [author] :261-266, K2 kit titles: step 5's no-card line "The card and this heir's key plates are in <the Executor row's title>'s kit." (texts.rs:619 NO_CARD_LINE) names "<row title>'s kit". No card carries that title once the Executor row has two kits ("Eve's kit (Co-signer)", "Eve's kit (Executor)"). The spec says it changes no kit-step text, but it changes the titles that this line refers to. Fix: name "<row title>'s kit (Executor)" when that row has more than one kit, or hand the line to the S6 spec by name. Conditions: an Executor row with a second role, and an heir in Executor mode naming it.
- M-4 [author] :15-17, "A row that holds one role sees and does exactly what it does today, except for the Roles checkboxes, the instruction and item 4's sentence" leaves out two single-role changes: Co-signer is disabled with PT-1 on `owner-heir(-tr)`, and a preset change unticks a lone Co-signer role ("Pick a role for <row title>.", §PM-2 :152-155). Add both to the exception list.
- N-1 [author] :258-259, "<k> is the number of `role` values" holds, but the mr-row headers say "four kits" for PM-01. Cite PM-01's four `kit` lines as the proof that role values = kits (they are gated).

## Machine checks run (this review)

- `scripts/preset-spec-gate.sh` on bf6da65: rc 0, "cites 67, walk texts 4, tests 17, mr rows 12, texts 6, failures 0".
- mr master vs the pin: `git diff --stat 93643997 origin/master -- crates` (origin/master 6e0e0672) is empty, so the installed `mr 0.1.0-alpha.1 (93643997)` is master's code and needed no build. `mr create --help`: `--role <name=role:seeds>` takes `creator|heir|cosigner|executor:<seeds>`, `<name>=creator`, `<name>=executor` or `<name>=helper`. `--heir-card <name=sealed|executor:helper|open>` takes one value per name. Every value §PM-5 sends (`<token>=creator|cosigner|heir:<letters>`, `<token>=helper`, `<token>=sealed|open|executor:<token>|executor:`) is in that grammar.
- The heir union rule (§PM-4), exhaustive over two people: the Creator holds every seat, and Bob ticks any Co-signer set, any Heir set (disjoint) and Executor or not, with the GUI's verdict computed from §PM-4. Every preset and `-tr` form was run with `--preset none` and `--preset classic` (3of5 classic with `--reorder-slot`): 18,164 `mr create` runs. Not one request that the GUI passes is refused by mr. For single-role heirs the GUI and mr agree exactly. The GUI refuses more only where Bob also holds a Co-signer set (Q6, intended).
- Random multi-person sample (seed 7): 3,000 requests, 1 to 3 extra rows, each with random Co-signer/Heir/Executor ticks and disjoint per-row sets, plus heir card modes sealed/open/`executor:<another row with helper>`. 624 had executor modes and 1,753 had four or more role values. Again, not one request that the GUI passes is refused by mr; every mr refusal was a heir check that §PM-4 also refuses. This supports §PM-8's answer: of role and heir-card refusals, only PM-09's `executor:` is reachable.
- Extra probe, not in the spec: circular executors, `heir1=heir:G`,`heir1=helper`,`heir2=heir:P`,`heir2=helper`, `heir1=executor:heir2`, `heir2=executor:heir1` on 3of5-2heirs: exit 0, 5 kits. The GUI can send this; it is not a refusal.
- §PM-7's five ratified test names and §PM-13's 17 closures: each test exists (grep), and each closed FOLLOWUP's text is real in S4/SPEC_ui at bf6da65, except A5 (moved to S3, still deferred), A10 and A14 (ratified, no text). The A10 date was checked: 2038-01-19 minus 457 days is 2036-10-19. The A1 number was checked: 39,321,000 s = 455.104 days. SPEC_ui's "names all 73 of `CreateRequest`'s fields" was checked against mr-codec request.rs@93643997 (73 fields, `shapes` and `hot_cold_seed` among them).
- Fix texts in this report: I-1 and I-2 are prose and layout only; they print no command or row (text-only).

## Case table (§PM-1 to §PM-5, decided output)

| Input | Output | Decided at |
|---|---|---|
| Co-signer on owner-heir(-tr), any row | disabled, PT-1, click ignored | :100-112 |
| Preset change to owner-heir with Co-signer ticked | Co-signer unticked with its letters; a lone Co-signer row gets item 2 | :152-157 |
| Creator + any other role | item 5 under card; mr PM-06 never sent | :173-175 |
| Co-signer + Heir | two sets, PT-3 labels, PT-2 disabling, union heir rule, two `role` values, `heir_card` under the Co-signer token | :114-128, :205-224, PM-01 |
| Co-signer + Executor | one set, "Seeds this person keeps", item 6 unchanged text (M-2), item 8 PT-5, `cosigner<n>=helper` | :176-185, PM-12 |
| Heir + Executor | one set, no self pill, `heir<n>=helper` | :79-83, PM-04, PM-08 |
| Co-signer + Heir + Executor | two sets, three kits, item 4 counts 3 | :252-259 |
| Untick a role / retick | its set's letters unticked one by one; number freed; retick gives an empty set and the lowest free number; Heir mode kept | :145-161 |
| Untick Executor named by an heir | heir keeps the mode, sends `executor:`; PM-09 at step 3 | :149-150, :234-236 |
| Heir union refused | WT-HEIR under the Heir set, seat names in seat order | :186-187, :205-218 |
| Order of PT-2 lines vs notices under one set | undecided (I-2) | — |
| "Has a wait" for A2 classic | undecided (I-1) | — |

## Design concern (ungraded)

- When an Heir row also holds a Co-signer kit or an Executor kit, that kit holds the mr1 card unsealed (PM-01's `kit cosigner1 (co-signer)` carries the card digest and re-mint lines). The chosen mode line can then overclaim. Executor's line says "the heir cannot see this setup's balances", and Sealed's line says "a broken seal shows that someone looked". Build my own already has the same shape (S4 multi-role), so this is not new to Preset.

## Round provenance

- r1, a first review: no previous fix round. Of the 2 C/I, I-1 comes from the fold bf6da65 (the architect's A2 text, applied by script) and I-2 from the author (fc2b86b/706c636).

C / I / M / N: 0 / 2 / 4 / 1
