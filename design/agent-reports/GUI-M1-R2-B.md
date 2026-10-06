# GUI-M1 R2, lens B: spec fidelity, UX safety and accessibility (dashboard, create wizard, shell)

Reviewer: independent adversarial reviewer (R2-B). Target: `bg002h/refugium-wallet` @ `431653e`
(branch `claude/project-thread-oljm4c`, diff from `5b8b456`). Read-only. Nothing was built or run
except a Python check (whitespace folded) of every string constant in `refugium-view` against the UI
spec and the mr sources at `a63892c`. Goldens were viewed at 1x next to the spike screenshots.

**Counts: Critical 0 / Important 9 / Minor 11 / Nit 4**

What holds up:
- **Verbatim texts.** All 19 wizard texts claimed as verbatim (`wizard/texts.rs` `SPEC`), all 12
  verbatim dashboard texts, the 4 shell texts and `GATE_STEP7` match the spec exactly. The
  placeholder helpers (`holder_way_out`, `check_in_sitting`, `verified`, `held_by`, `waypoint_move`)
  also match. `MR_PRESET_PRIVACY`, `MR_HEIR1_DUTY` and the three fixture refusals match mr-cli
  `create.rs` and mr-codec `error.rs`. Texts the implementers wrote themselves are labelled "pending U0".
- **Continue.** It cannot get past a standing refusal or a closed gate. A pending confirmation
  blocks it, along with the level switch and the rail. A `NoOverride` refusal has no action, and a
  consent is refused in Guided and on a live setup.
- **Secrets.** No `TextInput`, `LineEdit` or `TextEdit` exists anywhere under `crates/mr-gui/ui`. The
  hot-seed field is a `SecretPlaceholder` with role text and no value.
- **§5.4.** `amount`, `about_date`, the epoch numerals, Origin, Arabic numerals above XXXIX and the
  accessible names follow the spec's examples. The D-2 example renders word for word. Durations come
  from `mr_codec::hot::days_text` at 540 s per block: 65,535 blocks gives "409 days" and 52,560
  blocks gives "328 days", both correct.
- **§9.** No heir-privacy violation on the dashboard: sealed-kit plates are "held by <kit>" with no
  action. There is one shape risk, B-M7.

---

## Important

### B-I1 With no node, the dashboard drops every date. §4.2 says to show them, labelled "estimated, no node"
`crates/refugium-view/src/dashboard/format.rs:57-67` (`when`, `None => block(height)`),
`dashboard/mod.rs:929-937` (`epoch_view`: no tip gives an empty date),
`tests/dashboard_format.rs:154` and `tests/dashboard_model.rs:220`. Both tests assert the dates are
absent.

- **What is wrong.** UI §4.2 "No node at all": "The dashboard still shows every stored deadline height
  with its estimated date, labelled 'estimated, no node', and never an amount." Plan A2 says the same:
  "estimated dates when no node is reachable (never amounts)". The code reads §10.2's "dates are never
  invented" as "no dates", and the string "estimated" appears nowhere in the crate. The golden
  `dashboard-overview-regtest-no-node@1x.png` shows bare heights only. The D-2 text also loses its date.
- **Failure scenario.** A user whose node is down for weeks sees "Heir alone: from block 1,000" with no
  date anywhere. They cannot tell whether a deadline is next month or in five years: this is exactly
  the case §4.2's rule exists for.
- **Fix.** `DashboardData` needs a stored or last-known tip, or A2's stored estimated dates.
  `when(height, None)` and the column date should then render "<block>, about Mon YYYY (estimated, no
  node)". Invert the two tests.

### B-I2 Step 1 shows the draft's preset notes, not the selected preset's; mr's alternative (a to-deadline row) is missing
`crates/mr-gui/src/wizard.rs:295-303` (uses `draft.preset_notes`), `fixtures/wizard.rs:83-89`, and
`view.rs:249-251`, where `PresetView` carries no notes.

- **What is wrong.** The notes are computed once for the draft's starting preset. On the default
  `owner-heir` draft, picking `3of5-2heirs` (`select_preset`) still shows only the privacy note. mr's
  note "heir 1's `older(65535)` does not move with the epoch: the quorum must spend or refresh each
  UTXO within about 410 days, or heir 1 can spend it" is never shown. UI §8 step 1 also requires that
  `3of5-2heirs` "shows mr's alternative (a to-deadline row) worded by the library [B2-C1]". Neither the
  model nor the fixtures have that alternative.
- **Failure scenario.** A user picks the 3-of-5 preset and never sees the per-UTXO refresh duty. They
  fund, do not refresh within about 409 days, and heir 1 can spend.
- **Fix.** Put `notes: Vec<String>` and an `alternative: Option<Line>` (mr's to-deadline row) on
  `PresetView`, and render the selected card's notes.

### B-I3 The preset blurbs are the UI's own words, and one of them is wrong about when the heir spends
`crates/refugium-view/src/fixtures/wizard.rs:54-81`, golden `wizard-create-mainnet@1x.png`.

- **What is wrong.** UI §8: "Every plate list, count, kit, refusal, warning and note comes from the
  library; the UI never composes them." The blurbs are composed. "2-of-3 and heir: … An heir steps in
  if the keys are lost" contradicts mr's own description, "2-of-3, or the heir after the deadline"
  (`TEMPLATE_PRESETS`, mr-cli `create.rs:370-373`). The heir can spend after the deadline whether or
  not any key is lost. This wording comes from the approved spike, so it has survived one review
  already.
- **Failure scenario.** A user believes the heir path opens only on loss, never plans a move before
  the deadline, and the heir can take the coins.
- **Fix.** Use mr's description strings (the third field of `TEMPLATE_PRESETS`, through M0b) as the
  blurb, or send the blurbs to U0 with this sentence struck.

### B-I4 "Live" is worked out from the step position, so a setup resumed at step 8 after registering stays a draft and can be edited or abandoned
`crates/refugium-view/src/wizard/machine.rs:112-116` (`new`: Live only if `furthest > RegisterSigners`)
and `:253-255` (Live only when leaving step 8). `view.rs` `DraftView` has no lifecycle or
registration field.

- **What is wrong.** UI §8.2: "A setup becomes live at its first registration in step 8"; it is then
  read-only, and Abandon is "draft setups only". In the model, a draft resumed at step 8 is `Draft`.
  The same is true within one session while the user is on step 8: Back is allowed, and so are
  `request_edit` and `request_abandon` (`can_abandon` is true in `wizard.rs:405`). Both can put a live
  setup's plates on a destroy list, which §8.2 forbids.
- **Failure scenario.** The user registers on two Coldcards, closes the app, resumes, presses "Abandon
  this draft", and follows the list: they destroy the plates and wipe the seeds of a setup whose
  registrations are on the signers. A later step 9 elsewhere, or a hand-out, then targets a setup with
  no backups.
- **Fix.** The lifecycle (draft / live / retired) must be an A9 field of `DraftView` (A2's store), and
  the machine should only read it. Add a fixture "resumed at 8 with one registration" and a test that
  Abandon and edits are refused.

### B-I5 The §8.2 edit flow asks for destruction before any change exists, from a fixed per-draft list
`machine.rs:319-336` (`request_edit` sets `Pending::Edit` with `draft.plates_to_destroy`),
`view.rs:264-265`, `texts.rs:122-126`, golden `wizard-step2-edit-confirm@1x.png`.

- **What is wrong.** UI §8.2: "A change after the first plate is engraved shows the plates
  `plates_to_destroy` names… The same call names which seeds need a new export or sitting, and whether
  the check sheet needs a policy sitting… A draft registration the change invalidates is listed for
  deletion." `plates_to_destroy` is a function of the change: an ms1 plate depends only on its seed,
  and so on. The model holds one list per draft and shows it as soon as the user asks to edit a step,
  before anything is changed. The confirm button is the amber primary "Change it and destroy these
  plates". There is nowhere to put the seeds needing a re-export, the policy-sitting flag or the
  draft registrations to delete.
- **Failure scenario.** With real data, revisiting step 2 to look at a name shows a destroy list for
  a change that was never made. The user confirms the primary button and destroys good plates. If the
  list includes an ms1 plate whose seed another setup uses, that is the only backup of a funded seed.
- **Fix.** Make the change first and keep it pending. Then show
  `PendingEdit { change, plates, seeds_to_reexport, policy_sitting, registrations_to_delete }`
  returned for that change. Make the safe choice ("Keep everything") the primary button.

### B-I6 Confirming an edit clears every plate's "engraving completed" mark, including plates the change does not touch
`machine.rs:359-367` (`self.draft.plates.iter_mut().for_each(|p| { p.started = false; p.completed = false; })`).

- **What is wrong.** The per-plate mark belongs to A9 and is kept in A2's store (plan A9; UI §8 step
  6). §8.2 says that only the results the change invalidates are refused. This code resets every mark.
- **Failure scenario.** A plate engraved but left unmarked by a crash (the §10.3 case) loses its
  "started" flag. Once A9 persists the marks, the next-start guidance can no longer find it. Plates
  that are still valid also lose their "completed" mark.
- **Fix.** Remove the reset. The machine should not touch plate marks at all; A9 reports them after
  the change.

### B-I7 The navigation machine makes §8.2 and consent decisions that belong to A9
`machine.rs:327-333` (whether a confirmation is needed: `any_plate_engraved`, i.e. any plate
*started*), `:338-342` (`apply_edit`: every later step locked again), `:438-451` (a consent removes its
refusal locally), `:253` (live at leaving step 8, see B-I4).

- **What is wrong.** The brief and plan lane U say the screens hold no rule, and refugium-view only
  navigates over the verdicts it is given. Several §8.2 and A9a rules are made here:
  - A consent "clears" a refusal without the plan being run again. M0b `create_plan` decides whether
    the refusal still stands; a consent can surface new refusals.
  - Any edit, even with no plates, invalidates every later step. §8.2 refuses only the results the
    library names.
  - "First plate engraved" is read as "first payload started".

  The TODOs name A9, but nothing in the types forces the replacement, so these stand-ins will
  silently become behaviour.
- **Failure scenario.** In Advanced, `--accept-12-word E` is consented, the refusal disappears, and
  Continue opens. With the real library, the consent can expose a second refusal (for example
  `seeds … have 12 words`), but the UI has already moved on.
- **Fix.** `resolve`, `request_edit` and `confirm` should return a request (`ConsentRequested(flag)`,
  `EditRequested(step)`) that A9 answers with a new `DraftView`. The machine keeps only cursor, rail
  and pending-dialog state.

### B-I8 The Receive and setup model cannot express states that plan A2 must deliver
`dashboard/mod.rs:209-276` (`RefusalKind`, `WayOut`, `ReceiveData`) and `:280-299` (`SetupData`).

- **What is wrong.** Plan A2 and UI §7 Receive / §12 need at least the following, and none of them
  has a variant:
  - the "consents entered" question before the first hand-out after a restore;
  - the `--open-slot` case, which is §10.2's per-hand-out confirmation "showing which keys can spend
    and when", stored nowhere;
  - "every line mr's hand-out prints is shown with the address";
  - a compromised setup whose Receive is stopped (step (0));
  - a retired setup that "leaves Receive";
  - the longest-lead offer, which carries an address at a lead;
  - the first-hand-out case for Receive on a setup opened from its plates.

  The testnet4 fixture shows exactly the case that is mishandled: "Practice vault" is opened from its
  plates (D-5 unknown), yet Receive goes straight to a short-window refusal without first asking for
  the consent lines.
- **Failure scenario.** When A2 lands, these states have nowhere to go, and the cheapest patch maps
  them onto `Refused { Other }` or `Ready`. That loses the §10.2 confirmation, which is a guardrail
  against handing out an address the heir can already spend.
- **Fix.**
  - Add `ReceiveData::ConsentLinesNeeded`, `ReceiveData::OpenMemberConfirm { who_and_when: Vec<String> }`,
    `ReceiveData::Stopped` (compromised) and `ReceiveData::Retired`.
  - Add `Ready { handout_lines: Vec<String> }`, `LongestLead { lead_days, … }` and a setup `state`
    enum (live / retired / compromised).
  - Fix the testnet4 fixture to ask for the lines first.

### B-I9 The §10.3 plate guidance is not shown "at the next start"; the running app always loads a clean store
`crates/mr-gui/src/wizard.rs:66-70` (`install` always uses `fx::store_clean()`) and `:44-48`; the
guidance renders only in the wizard (`create.slint`). Golden `wizard-step6-resumed@1x.png`.

- **What is wrong.** The plan U3 Done-when is: "the online app restarted with a plate not marked
  'engraving completed' shows that guidance verbatim, and with none, shows none". UI §10.3: "On the
  next start, when the profile … shows work in progress, Refugium says what to check." In the app, the
  guidance appears only after the user opens Create, and only when a test or the screenshot harness
  calls `load(…, store_with_unfinished_plate())`. Opening the profile and staying on the Overview
  shows nothing. The test passes only because it injects the store into the wizard.
- **Failure scenario.** The app crashes mid-step-6. On restart the user lands on the Overview, sees
  no guidance, later marks the half-engraved plate "completed" from memory, and ships a spoiled plate
  in a kit.
- **Fix.** Show the guidance at profile open: a shell or Overview notice, or a D-2 item (see gap 4
  below). Have the stand-in profile fixture carry the store, and test it on the Overview route.

---

## Minor

### B-M1 Invented dates and no stand-in marker on wizard steps 1 and 2 of the mainnet profile
`fixtures/wizard.rs:27` (`HEIR_DEADLINE = "… about Sep 2032"`) and `:105-181` (step 1 and step 2
have `stand_in` empty).

- **What is wrong.** On the mainnet fixture (tip 912,345 at 2025-08-24), block 1,260,000 is about Aug
  2031 by mr's rule, so the wizard and the dashboard disagree by a year. Steps 1 and 2 also show
  people, seats, refusals and dates with no "sample data" marker, unlike the dashboard's kicker.
- **Fix.** Mark every fixture-fed step and compute the sample date from the profile's tip, or say
  "sample".

### B-M2 The wizard's fixture amounts always say "BTC"
`fixtures/wizard.rs:427` ("Hot-balance ceiling: 0.01000000 BTC").

- **What is wrong.** The wizard loads the same draft for every profile, so a signet or regtest
  profile shows "BTC". §4.2 sets the units: sBTC, tBTC, rBTC.

### B-M3 The D-1 colour dots misuse amber and ice
`ui/dashboard/dashboard.slint:470-473`, `dashboard/mod.rs:707,716,724`.

- **What is wrong.** The spending-wallet card (and the waypoint card) get an amber dot with no icon
  and no action. §5.1 says amber is "**Only** for things that need the user to act", and colour never
  carries meaning alone. Every setup gets an ice ("funded") dot, including "0 funded members" (golden
  `dashboard-overview-mainnet@1x.png`, "Owner and heir").
- **Fix.** Use a neutral dot. Use ice only when funded, with the tag.

### B-M4 The hot-seat confirmation is a static amber line, not a confirmation
`fixtures/wizard.rs:160-165`.

- **What is wrong.** It is shown in Advanced on every step 2, including drafts with no hot seat
  (golden `wizard-step2-consent-advanced`). Its `<date>` is filled with "block 1,260,000", a height
  presented as a date (§5.4: date with the height beside it).
- **Fix.** Make it a confirm control, shown only on a hot seat, filled "block H, about Mon YYYY".

### B-M5 A consent is one click, then vanishes from the screen with no record and no undo
`machine.rs:211-219` (`standing` filters consented refusals out), `wizard.rs:327-329`.

- **What is wrong.** "Consent: --accept-12-word E" attests a fact that mr makes conditional ("only if
  its word 1 came at random"). After the click, the refusal and the consent disappear, including after
  switching back to Guided, so the user cannot see or withdraw what they consented to.
- **Fix.** Keep consented refusals listed as "Consented: <flag>" with a withdraw action. The question
  of an attestation step goes to A9a (gaps).

### B-M6 `format::when` duplicates mr's `tip::height_when` and misses its open-row case
`format.rs:57-67`, `dashboard/mod.rs:932-936`.

- **What is wrong.** The "reached" comparison is re-implemented twice. The open-row case ("any time,
  an open row") is dropped, so an open row's lock renders as "block 1, reached".
- **Fix.** Call `tip::height_when(height, tip, open)` and reformat only its date.

### B-M7 The view decides which plates can be re-checked, without knowing where they are kept
`dashboard/mod.rs:848-853`; `PlateData` has no kit or sealed field.

- **What is wrong.** Re-check availability is derived from kind and `HeldBy`, so a rule lives in the
  view. Nothing stops an amber "Re-check mk1 plates" on mk1 plates that sit in an heir's sealed bag.
  §7 D-4: "Nobody is asked to open a sealed bag"; §9.
- **Fix.** Have A2 supply `recheck: Option<RecheckAction>` per plate, plus `sealed: bool`.

### B-M8 A step has only one primary action and one gate, so the Mint gate is never exercised
`view.rs:186-190`, `fixtures/wizard.rs:227-258`.

- **What is wrong.** Step 4 has two actions (Mint, then Continue), each with its own §8.1 gate. The
  model gates the primary action only on the next step's entry verdict. `step4(false)` ("Seed B:
  result code missing") is never used; if it were, Mint would be enabled beside the missing code,
  because the step-5 entry is `Open`. §8 step 4 says "the disabled reason names the letters still
  missing", and no fixture shows it.
- **Fix.** Give each step an `action_verdict`, and add a fixture with Mint closed.

### B-M9 The step 6 failure row and the §10.3 guidance are shortened
`fixtures/wizard.rs:324-327`, `texts.rs:143-153`.

- **What is wrong.** The disconnect/jam row drops §8 step 6's "if custody was broken, run an image
  check, rows C6 and C7, before the cycle is run again". The next-start guidance gives only step 6's
  direction, while §10.3 also points to §8.2 and §4.6.3 "Resume" and the wipe rule.

### B-M10 Dates on test chains appear without mr's caveat
`dashboard/fixtures.rs` (testnet4, signet, regtest).

- **What is wrong.** mr's `tip::TEST_CHAIN_NOTE` says the dates on those chains "are rough". §10.2:
  "Every mr guardrail is shown with mr's text."
- **Fix.** Show mr's note on non-mainnet profiles beside the dates.

### B-M11 The signet "2 of 3, one heir" fixture does not match mr's `2of3-heir`
`dashboard/fixtures.rs:258-270`.

- **What is wrong.** It has a relative heir path ("Heir 1 alone: 328 days after each deposit") and
  "Heir 1 with any 1 of 3". mr's preset is `thresh(2,…)` or `pkh(@3)` + `after`, with no relative
  path. The D-2 Refresh example on a preset-named shape teaches the wrong semantics.
- **Fix.** Name it as a Manual template, or use the 3-of-5.

---

## Nits

- **B-N1** mr's texts are rendered with raw Markdown backticks ("`--accept-12-word E`",
  "`after(1260000)`"); see goldens step 1 and step 2. Decide with U0 whether backticks become
  monospace.
- **B-N2** `dashboard.slint:856,861`: "Receive to the spending wallet" and "Send from the spending
  wallet" are written in Slint, not in `texts.rs` as pending U0. The rule is that every string comes
  from refugium-view.
- **B-N3** `wizard.rs:263`: the "STEP VI OF IX" kicker is plain text, so a screen reader reads Roman
  letters. The rail's spoken label already says "Step 6"; use the same.
- **B-N4** `parts.slint:394`: a preset card's accessible label omits its paths (who spends when), so
  a screen-reader user picks a preset without hearing the heir deadline from the card itself.

## Goldens against the spike

The goldens keep the spike's look: tokens, Cinzel numerals, epoch columns, the amber banner, preset
cards and the rail. The differences are deliberate and fine:
- 8-decimal amounts;
- the Origin column with the shield;
- the setup picker;
- the wizard inside the shell's sidebar;
- 9 steps instead of 7;
- "Leave for now" instead of Cancel.

At 1440×1080 the wizard's Continue sits below the fold on every step. That is acceptable given the
Flickable and `tests/scroll.rs`, but the disabled reason is clipped in the 1x goldens, so a sighted
user scrolls to learn why Continue is off. Consider pinning the action bar.

---

## Spec gaps needing an owner ruling

1. **§5.1 "on bars, a hatched fill" vs §7 Open "solid bar".** Recommend amending §5.1 to "every amber
   state but Open"; the implementation follows §7.
2. **D-2 "the earliest …" (one item) vs §7, §8.1 and §11 each adding D-2 items.** Recommend: one
   prominent earliest epoch item, others listed below it in A2's order (as built).
3. **Pending-U0 wording** (D-2 Move/Open sentences, Receive disabled reason, signer gap, lookup
   states, edit/abandon dialogs): U0 owner to word them. No spec change.
4. **Where the §10.3 plate guidance appears at start.** Recommend: at profile open, as a D-2 item
   and on the wizard (fixes B-I9).
5. **§10.3 "never an engraving" vs "treat an unmarked plate as spoiled".** Recommend: the guidance
   asks whether the SeedHammer finished and showed the digest. If yes, mark it (the closing sitting
   checks it anyway); if not, or unsure, it is spoiled.
6. **"A plate not marked" means started-and-not-marked.** Recommend confirming this reading as built.
7. **Step numerals in Roman/Cinzel, which §5.2 and §5.4 reserve visually for epochs.** Recommend
   Arabic step numbers ("Step 6 of 9") to avoid "Step III" / "Epoch III" confusion; needs Brian, since
   the mockup was approved.
8. **Consents in Guided and Manual.** Recommend: offered only in Advanced and Manual (as built), and
   A9a's table marks for each flag whether its consent needs an attestation step. For
   `--accept-12-word`, the user confirms "word 1 came at random" in words (plan §9 item 12).
9. **"verified <date>" date format.** Recommend the UTC calendar date in words ("verified 20 Aug
   2025"). It is a record date, not a block conversion, so "about Mon YYYY" does not apply.
10. **No-node estimated dates (B-I1): which tip?** Recommend the last tip A1 saw, stored in the
    profile with its height and date, and the label "estimated, no node".
11. **Preset blurbs (B-I3).** Recommend mr's preset descriptions as the source; any extra sentence
    goes through U0.
12. **"Live" with registration still a stand-in.** Not a gap: §8.2 is clear ("first registration").
    The model must take it from A9 (B-I4). No ruling needed.
