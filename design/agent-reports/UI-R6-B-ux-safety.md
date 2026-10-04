R6-B: 0 Critical / 9 Important / 15 Minor / 4 Nit

# R6 review, lens B (UX and safety): SPEC_ui_refugium_wallet.md draft 7

- **Spec:** `refugium-wallet/design/SPEC_ui_refugium_wallet.md`, draft 7 (64711b7, 861 lines). "Lnn" is a line of that file.
- **Ground truth:** `mnemonic-refugium/design/SPEC_refugium_mr1.md` (master 384a9a1). Passages read this round:
  - §7a "Hot device lost or stolen" (L13512-13645), covering scope, the order (0) to (4), the clean signer, the destination rule and the waypoint (c);
  - `mr verify --seat-lines` (L11885-11915): it prints "seed <n> → seat @<i> (agrees with its seat-key line)" and **no `sc:` line**, and "it proves the heir's seeds and not the card, which the creator's run proved before sealing";
  - §5c heir card modes, the seat-key lines (L6835-6860);
  - the seat check `sc:` (L12140-12165, L13405-13420);
  - the letter-clash refusal "make a new seed for one of them with a free letter" (L6418-6427);
  - the closing checklist's hot device check (L11280-11301).
- **Previous round:** `UI-R5-B-ux-safety.md` (disposition in Part 1).
- **Owner rulings respected:** desktop first; creator first; Guided/Advanced/Manual; dashboard; heir cards sealed by default; Origin; D13; D14 (seeds made on Coldcard, Jade or dice with word 1 random; typed into the SeedHammer, which checks count and distinct letters before engraving, with remakes on a clash; the offline computer runs the rest; one shared BIP-85 hot child made on the parent's signer). The 24-word default is pending with the owner and is not argued here. No finding re-argues a ruling; findings that touch D14 target the text as written.

**Answer:**
- Draft 7 fixes R5-B's Critical. The written check sheet, with the step-9 address and the spending line, gives steps 8 and 9 an offline anchor on both routes, and `kc:` is gone.
- Most of R5-B's Importants hold.
- No new Critical. The new Importants cluster around four things:
  - **the side-by-side seed sitting:** cold words are displayed next to an online computer; temporary heir seeds persist in Seed Vault with no gate to clear them; a resume can leave a stale key exported;
  - **results typed back as unbound text;**
  - **the compromise flow:** a destination is never verified on its own signer, and the waypoint is untracked, which heirs cannot afford;
  - **the closing sitting:** its typing volume, and the one place where a holder-made sealed heir's seat on the card is bound to the kit sheet only by a visual xpub comparison.

---

## Part 1. R5-B disposition

| R5 id | Verdict | Notes |
|---|---|---|
| R5-C1 fallback route loses the registration anchor | **HELD** | The check sheet (L289-297) carries the policy check, the first and last 10 characters of the step-9 address and the spending wallet's first address. Step 8 (L632) ticks the device's own address view at the planned index against the sheet, adopted step-4 registrations included. Step 9 (L633) ticks the same line. Later members get an address-check sitting (L419-420, L444-445). `kc:` is removed everywhere. Residuals: the 20 characters carry about 80 bits rather than 100, because the prefix is fixed (R6-N2); and a spending-line failure has no path (R6-I4). |
| R5-I1 sealed heir handles the bag | **HELD** | §4.6.5 Runs (L411-413) and Holders (L427-432) use `--seat-lines` without opening the bag. Residuals: `--seat-lines` prints no `sc:` line, so the read-aloud does not exist (R6-M1); and for a *holder-made* sealed heir seed, the card is bound to the kit sheet only visually (R6-I8). |
| R5-I2 policy paper lost or stale | **HELD** | A seed-free policy sitting (L295-297, L443), and §8.2 names when it is needed (L658-659). Residuals: the closing sitting's refusal does not name the route, and a seed-free sitting cannot re-issue the spending line (R6-M5). |
| R5-I3 untracked paper transcripts | **HELD** | "Type it into the SeedHammer from the signer's screen … never via paper" (L330-332); dice are entered on a Coldcard (L325). The side-by-side arrangement adds a new exposure (R6-I1). |
| R5-I4 Coldcard entropy gate after engraving | **HELD** | Firmware is read before any seed is made (L311-322, L627), with a failure row. Residual: the yes/no question about an existing seed has no "don't know" (R6-M10). |
| R5-I5 device slots | **HELD, residual** | The load schedule and Coldcard temporary seeds are in (L344-348, L626), and the guide never wipes a master to load another. New: Seed Vault persistence and the ungated clearing (R6-I2); the order of masters and temporary seeds (R6-M13). |
| R5-I6 no plate-to-words route | **PARTLY HELD** | §4.6.6 "Load a seed from its plate" exists (L436-440). §12 L791 still says "Keys for signing seeds come from their signers" and does not route plate-only seeds; the "clear after signing" text is missing; and the per-signing registration of a temporary seed is unaddressed (R6-M2). |
| R5-I7 fingerprint before passphrase | **HELD (moot)** | The SeedHammer shows only the letter; the fingerprint comes from the USB export after the passphrase is set (L341-343). |
| R5-I8 holder letter clashes | **PARTLY HELD** | Holders' letters enter the plan first and "letters free" is shown (L333-340, L626). Missing: what happens when two holders' *existing* seeds clash, who remakes, what the holder plan shows, and any gate that holder letters are in before step 3 (R6-I9). |
| R5-I9 compromise flow vs mr1 §7a | **HELD, residuals** | Scope, order (0)-(4), the clean signer for X and the start-screen entry all match mr1 L13512-13645. Missing: "tell every payer not to reuse one it already has", and stopping the spending wallet's Receive (R6-M3); mr's "own cold keys path open, never an heir-only row" in (a) (R6-M4). New: destination verification and the compromised host (R6-I5); waypoint tracking (R6-I6). |
| R5-I10 open-from-plates restores the thief's child | **HELD** | §12 L803-807 asks why; §4.6.6 L446-449; §10.3 L749-752. |
| R5-M1 letter exhaustion | HELD | L337-340. The figures check out: 18 %, 33 %, 50 %, 78 %, and 8.83 seeds made for 7. |
| R5-M2 heir seeds wiped too early | HELD | Item 4 (L356-358). See R6-I2 for the new gap it opens. |
| R5-M3 public results on the SeedHammer | HELD | L281-284. |
| R5-M4 Send clipboard theatre | HELD | L538-544. |
| R5-M5 exact member and index | HELD, residual | L417-420, L628, L633. What happens when `current` drifts by step 9 is unspecified (R6-M7). |
| R5-M6 holder read-aloud with no counterpart | HELD in intent | It compares against the kit sheet. But see R6-M1: a sealed heir's run prints no `sc:`. |
| R5-M7 misleading §12/§4.6.6 lines | HELD | L795-797, L446-449. |
| R5-M8 accessibility | PARTLY HELD | L271-272, L512-514. The claim that a screen-reader user "runs every sitting on the offline computer" is false for ms1 engraving, which only the SeedHammer touchscreen does (R6-M8). |
| R5-M9 `kc:` retired | HELD | No `kc:` remains. |
| R5-M10 "what you will need" | PARTLY HELD | It now names seeds, plates, sittings, remakes and the firmware floor. It still gives no typing volume and no time per sitting (R6-I7). |
| R5-M11 retire unfunded live setup | HELD | L666-667. |
| R5-M12 dice | HELD | L324-325. |
| R5-N1 8-digit fingerprint | HELD (moot) | |
| R5-N2 policy check looks like a seed | HELD | "Check sheet: not a seed", with a word list disjoint from BIP-39. |
| R5-N3 D-row order | HELD | |

**Regressions:** none. One new misstatement: the Holders paragraph has a sealed heir read an `sc:` line their run does not print (R6-M1).

---

## Part 2. New findings

### Critical

None.

### Important

#### R6-I1. The side-by-side seed sitting displays every cold seed's words in view of the online computer

- **Where:** §4.6.3 intro (L307-309: "The online app, the signer and the SeedHammer sit side by side; the online app never sees a word"), item 2 (L323-343), step 3 (L627).
- **Problem:**
  - D13's threat is a compromised online computer.
  - Draft 7 has every cold seed displayed, word by word and for minutes at a time, on a signer that sits beside that computer. Each seed is also typed on a touchscreen beside it, while the signer stays plugged into it by USB for the export.
  - A laptop webcam at arm's length can resolve a Coldcard Q's or a Jade's screen, and the SeedHammer's on-screen keyboard taps.
  - "The online app never sees a word" is true of the app but not of the machine.
  - This is the one moment in the product when every cold seed is shown, heirs' included, and it happens next to the one device the design distrusts.
- **Fix:**
  - Split the per-seed sequence into two phases.
    - **(a) Words phase.** The online computer is closed, or its camera covered, and turned away. The signer is unplugged from it. Make the seed, type it into the SeedHammer and check the letter.
    - **(b) Export phase.** The signer's words are no longer on screen. Plug in, export the key and type the letter.
  - The step-3 screen starts phase (a) with "Close this computer's lid or cover its camera now; reopen it when the SeedHammer shows the letter".
  - The step-1 card lists "a camera cover".
  - Drop "never sees a word" as a reassurance, or qualify it.

#### R6-I2. Temporary heir seeds can persist in the creator's Coldcard (Seed Vault), and their clearing is neither gated nor ticked

- **Where:** §4.6.3 item 2 "Device slots" (L344-348: "temporary seeds (Seed Vault)"), item 4 (L356-358: "cleared from their temporary slot after the closing sitting passes"); §10.3 L753-755 ("any other seed (an heir's) only on its plate"); §8.1.
- **Problem:**
  - With Seed Vault on, a temporary seed is stored in the Coldcard's flash under the master PIN and survives power-off.
  - Item 4 tells the user to clear heir seeds after the closing sitting, but:
    - no step, tick or closing-checklist line records that it was done;
    - D-2 never reminds;
    - step 7 and §8.1 do not gate on it.
  - A creator who forgets keeps every heir seed on the same device as a signing seed. One stolen Coldcard plus its PIN then gives the thief the heir path at its deadline, in `2of3-heir` for example, without a second device. That defeats the separation the kits exist for and breaks §10.3's invariant.
  - Without Seed Vault the opposite holds: a temporary seed vanishes at power-off, so "cleared after the closing sitting" is meaningless, and the closing sitting must read the seed from its plate. The text should say which case the schedule assumes.
- **Fix:**
  - The load schedule states whether Seed Vault is used.
  - *Default*: Seed Vault off for heir seeds, so a temporary seed lives only until power-off and the closing sitting reads it from its plate.
  - If Seed Vault is used, step 7's online pass adds a required tick per seed: "Seed <L> deleted from Seed Vault on <device> (Seed Vault > <L> > Delete)". Step 8 does not open until every one is ticked. D-2 shows any that are outstanding, and the kit notes' device line lists none.

#### R6-I3. What a sitting hands back is free text that nothing binds: a resume leaves a stale key exported, and every seed gate can be passed by typing a word

- **Where:** §4.6.3 item 5 (L359: "typed into the online app per seed: 'plate verified'"); Resume (L361-366); §4.6.5 Output (L423-425: "a short result line per run"); step 7 (L631); §8.1 (L637-649: "There is no 'continue without verifying'").
- **Problem:**
  - **Stale key.** Resume wipes and remakes a Jade seed that has no plate (L363-365), and a temporary seed lost at power-off is remade the same way. The key and letter already exported for the old seed stay in the online app. Nothing says to discard them, and "plate verified" names a letter only. So a mint can proceed with a key whose seed no longer exists. The closing sitting catches it, but only after step 6 has engraved roughly 50 to 60 public plates, all of which must then be destroyed.
  - **Unbound gates.** "plate verified" and the closing-run result lines are plain words a user can type without running anything. §8.1's promise of no "continue without verifying" holds only for an honest, patient user. An impatient first-time creator ("I'll do the closing sitting later") can register and receive.
- **Fix:**
  - **Bind each result to its inputs** with a short code the sitting shows and the online app can recompute but the user cannot guess:
    - for a plate, `L-<first 8 hex of the no-passphrase master fingerprint>`, which the SeedHammer can compute from the words. The online app compares it with the exported key's fingerprint when the seed has no passphrase, and with the letter alone otherwise;
    - for a run, 4 words from a hash of (plan id, run name, card digest, "pass").
  - **Resume** marks every remade seed's exported key and letter void in the online app: "Seed <old L> was remade; export the new seed's key".

#### R6-I4. Hot-child parentage is confirmed only at step 9, after the setup is live, and a failed spending tick has no path

- **Where:** §4.6.4 L390-392 ("That the words are child i of the parent is confirmed by the closing sitting, which shows the child's first address on the check sheet"); step 9 spending tab (L633); step 8 makes the setup live (L632); §4.1 `verify_set` re-checks "the hot seat against the parent's child", which covers hot *seats* only.
- **Problem:**
  - For the default cheap-wallet-only setup, nothing compares the typed child with its parent until the user ticks the spending line at step 9. By then:
    - the card, whose child entry `<parent>/<len>/<i>` was minted from the typed public record, is engraved;
    - the setup is live and read-only (§8.2).
  - A child typed at the wrong index, or with a wrong word that still passes the checksum (1 in 16 for 12 words), fails the tick with no stated next action. If the user skips the tab, spending Receive (§7 L613-614) does not gate on that tick at all. Funds then sit in a wallet the card does not name, and an heir or a recovery derives an empty one.
- **Fix:**
  - The closing sitting compares the hot child derived from the parent (with its passphrase, via `hot_child`) at the card's child entry against the online app's public record carried in the plan: fingerprint and first address. A mismatch fails a run, and that gates step 8.
  - The failure text: "The words in Refugium are not child <len>/<i> of seed <P>: re-type the child (step 3) and re-mint before engraving again".
  - Spending-wallet Receive is gated on the step-9 spending tick.

#### R6-I5. The compromise flow never verifies a destination on its own signer and still runs on the computer it has declared compromised

- **Where:** §7 L545-573 ("on the spending wallet and on the start screen of a fresh install"; "(c) a cold single-signature waypoint whose address is prepared before anything else"; "(3) A new set (a new setup, through Create)").
- **Problem:**
  - "Nothing is signed with X on this computer" covers X. It does not cover building the sweep PSBTs, or showing the destination, for the cold-path sweeps in (1) and (4) and the cheap sweep in (2).
  - Started from the spending wallet on the suspect computer, the flow takes the destination from that computer's screen:
    - "prepared before anything else" for (c);
    - a Receive on another setup for (a).
  - The cold signer shows the output address, but the user compares it with the very screen that may be lying. That would send every compromised setup's cold funds to the attacker. Default cheap-wallet-only setups risk only the hot balance; setups with a hot seat (Advanced) risk the whole setup.
  - Step (3) runs Create on the suspect machine. The closing sitting and the check sheet protect the new card, but the new hot child must not be typed there, and the text does not say so.
- **Fix:**
  - On the computer declared compromised, the flow does (0) and then stops: "Continue on a clean computer: a fresh install, then 'Open a setup from its plates'". It offers to export (0)'s labels for printing.
  - Every destination is read from **the destination's own signer**:
    - (a): that setup's Receive shown on its registered signer;
    - (c): the waypoint signer's own single-sig address view.
  - The sweeping signer's output screen is ticked against that signer's screen in full, never against Refugium's.
  - Step (3) states "Create the new setup on the clean computer; its hot child goes there".

#### R6-I6. The waypoint (c) is untracked, so funds parked there are invisible to the dashboard and lost to heirs

- **Where:** §7 (1) and (2) (L562-567); D-1, D-2, §11; mr1 L13588-13591 ("(c) … a plain cold single-sig wallet of yours, outside every card, as a waypoint: no heir finds it until you move it into (b), which you do as soon as (b) is in every kit").
- **Problem:**
  - After a race, the coins sit in a single-sig wallet that no card names. The app neither watches it nor nags.
  - A creator who falls ill or dies during the weeks before the new set is in every kit leaves funds no heir will ever look for.
  - On a decades-long product, a temporary state needs a tracker. This is the one remaining state in the product where funds rest outside every card.
- **Fix:**
  - When (c) is chosen, the app records the waypoint's descriptor or xpub, read from its signer (public), and watches it.
  - D-1 shows "Waypoint (heirs cannot find this)".
  - D-2 shows, in amber, "Move <amount> from the waypoint into <new setup>", plus a deadline the user sets, until the waypoint is empty.
  - The creator's kit notes get a line, printed at the time, naming the waypoint's signer, so a helper knows to look.

#### R6-I7. Total burden: the closing sitting asks for several thousand typed characters in one sitting with seeds in memory, and it has no resume or split

- **Where:** §4.6.5 Input (L402-407); step 1 card (L268-272); §14 item 6 ("about 63 plates for the 3-of-5 preset"); §4.6.2 "Secrets in memory only".
- **Count for a solo `3of5-2heirs` creator** (one-person kit set, Guided, no passphrases, SeedHammer route):
  - **Devices:**
    - an online computer with a synced Core node;
    - an offline x86 computer with the Sitting image (needed on every route, since the closing sitting runs only there);
    - the SeedHammer and its plate stock;
    - 3 signers: Coldcard EDGE or Jade, with a Coldcard for the temporary heir seeds;
    - a dedicated USB drive and a wired keyboard;
    - about 70 plates;
    - the check sheet.
  - **Sittings:** a seed sitting of about 5 seeds plus about 1.5 remakes, roughly 150 words typed on a touchscreen; the hot child, 12 or 24 words typed online; about 58 public plates engraved, many hours of engraver time; then the closing sitting, where the user types:
    - each kit's copy of the card;
    - roughly 50 mk1 strings of about 100+ characters each;
    - 5 seeds, from their plates or signers;
    - copies 3 check lines by hand.
  - That is about 6,000 to 8,000 characters in one offline sitting. Then come 3 device registrations, each with an address tick, and holders' sittings when holders made seeds.
- **Problem:**
  - The spec saves typed public strings to the drive (L406-407) but never says the closing sitting can resume. Seeds are in memory only, so a crash or end of day means re-typing every seed, and nobody knows whether the saved public strings carry over.
  - The step-1 card still gives no typing volume and no time per sitting (R5-M10 residual).
  - Fatigue at this volume is where users start skimming or abandon, and both end in an unverified set.
- **Fix:**
  - Make the closing sitting **resumable**. Saved public strings (keyed by plan id and card digest) carry over; seeds are re-entered only for the runs still open; runs are grouped so each seed is typed once per session.
  - Allow **per-kit sessions**, since each kit run needs only its kit's seeds.
  - The step-1 card and step 7 show "about N characters to type, about H hours; you can stop after any run".
  - Keep "Plates per sitting" as in draft 7.

#### R6-I8. A holder-made seed of a sealed or executor-mode heir is bound card-to-kit-sheet only by a visual xpub comparison, and that link carries the heir's path for decades

- **Where:** §4.6.5 Kit sheets (L421-422: "the sitting shows each kit's 'seat key:' lines, which the user compares with the printed kit sheets before sealing any bag"); Holders (L427-432); §4.6.1 L251-254 (a holder's key record arrives through the online app); mr1 L11912-11914 (`--seat-lines` "proves the heir's seeds and not the card, which the creator's run proved before sealing").
- **Problem:**
  - When the creator makes the heir's seed, the closing sitting checks that seed against the card, which is robust.
  - When the heir made their own seed, no run with a seed ever touches the card's heir seat:
    - the creator has no seed for it;
    - the heir's `--seat-lines` run checks their seed against the **printed kit sheet**, which the online app produced.
  - A compromised online app at mint can therefore put its own key on the card's heir seat and print the honest key on the kit sheet. The heir's check then passes. The only defence is the creator comparing about 111-character xpubs by eye, which is the same skim-prone comparison R5-C1 removed from step 8.
  - The loss arrives at the heir deadline, decades later: the attacker spends the heir path and the real heir cannot.
- **Fix:**
  - In the closing sitting, the user **types** each holder-made sealed or executor seat's "seat key:" xpub from the printed kit sheet (one line per such seat), and the sitting compares it with the steel card by machine.
  - Alternatively, the kit sheet prints each seat-key line's `sc:` (20 hex), the sitting shows `sc:` computed from the steel card, and the user compares 20 characters.
  - Either way the comparison is a gated run result, not a visual instruction.

#### R6-I9. Letter clashes involving holders still have no owner or order: two existing holder seeds can clash, and nothing gates on holder letters being in before step 3

- **Where:** §4.6.3 item 2 "Check the letter" (L333-340: "holders' letters, which go into the plan first"); step 2 (L626); mr1 L6418-6424 (refusal: "make a new seed for one of them with a free letter").
- **Problem:**
  - Draft 7 adopts "holders first" as a sentence, but:
    - step 3 does not wait for holder letters;
    - nothing says what a holder's own plan shows;
    - there is no rule for when a holder's seed clashes with a creator seed that is already engraved.
  - Two co-signers bringing **existing** seeds clash with probability 1/16 per pair, and with 4 existing holder seeds 33 %. Neither can remake without a new seed, a new plate and a new key export, and the spec has no flow for it. mr's refusal then appears at mint, after the creator's plates are engraved.
- **Fix:**
  - Step 3 is disabled until every holder-made seed's letter (and its fingerprint, for a seed reused from another setup) is entered, or the holder is marked "will make a new seed after the creator", in which case the holder plan lists every taken letter and the holder's sitting runs the check.
  - On a clash between existing holder seeds, the text names which holder makes a new seed: *default*, the one whose seed serves no other setup. It also says what that costs: a new plate and a new key record.
  - An existing holder seed always wins against an unengraved creator seed.

### Minor

- **R6-M1. A sealed heir's `--seat-lines` run prints no `sc:` line** (§4.6.5 Holders L429-431).
  - Problem: mr1 L11904-11906 prints only "seed <n> → seat @<i> (agrees with its seat-key line)". The instruction "They read their seat's `sc:` line (from their own run) to the creator" cannot be followed by a sealed or executor-mode heir.
  - Fix: for those heirs, they report "pass" plus the seat number from their run, and the creator ticks it; for open heirs and co-signers, keep the `sc:` read-aloud from their card run.
- **R6-M2. Plate-only seeds, residuals** (§12 L791; §4.6.6 L436-440).
  - Problem:
    - §12 still says keys for signing seeds come "from their signers" and does not route a plate-only seed to "Load a seed from its plate";
    - nothing says "clear the seed from the signer after signing";
    - a temporary seed on a Coldcard keeps no miniscript registration once cleared, so every signing with a plate-only seed needs a fresh registration and a check-sheet tick, which neither D-5 nor the move procedure plans.
  - Fix: route plate-only seeds in §12; add the clear-after-signing text to §4.6.6 and the kit notes; let the move or spend flow plan the per-signing registration and tick.
- **R6-M3. Compromise (0) leaves the spending wallet receiving and omits mr's payer line** (L554-557).
  - Problem:
    - after the report, the spending wallet's own Receive (§7 L613-614) and "Move the excess" still work on the reporting computer;
    - mr1 (0)'s "tell every payer not to reuse one it already has" is absent.
  - Fix: (0) disables spending-wallet Receive at once, and shows mr's payer instruction.
- **R6-M4. Destination (a) is narrower in mr than in the spec** (L562-564).
  - Problem: mr1 requires (a) to be "already in every kit" with "a path of your own cold keys … open", and forbids "a member whose remaining paths are only an heir's or a co-signer quorum you cannot assemble now" (an `owner-heir` row with the hot path `off`). The spec says only "a member of another setup where no lost child fills a seat".
  - Fix: state mr's conditions, and let the library filter (a).
- **R6-M5. The policy sitting cannot re-issue the spending line, and the closing refusal does not name the route** (L292-297, L408-409, L443).
  - Problem: the spending line needs the parent seed, but the policy sitting is seed-free. A sheet lost between step 7 and step 9's spending tick therefore has no seed-free replacement for that line.
  - Fix:
    - the policy sitting re-issues the policy and address lines;
    - the spending line comes from an address-check run that takes the parent seed, or from the step-9 spending tick re-run in a sitting;
    - the closing sitting's mismatch text names "policy sitting".
- **R6-M6. The policy check is written at step 1, before step 2 can change the template** (L291-292).
  - Problem: step 2 can add a hot seat (Advanced), and a round pre-check can bump a round. Both change the template or its settings, so the step-1 sheet is stale at once and a policy sitting is needed before anything is engraved.
  - Fix: write the policy check when the plan is final, at the step-4 pre-flight, before mint.
- **R6-M7. Step 9's fixed member versus `current`** (L417-420, L633).
  - Problem: if the tip moves past the lead between step 4 and step 9, `current` picks another epoch. Step 9 says both "`current` picks" and "the ones fixed at step 4", and gives no rule when they differ.
  - Fix: if they differ, step 9 refuses the fixed member and routes the user to Register plus the address-check sitting for the new one, saying why.
- **R6-M8. The accessibility route is false for engraving** (L271-272, L512-514).
  - Problem: ms1 plates are made only from words typed on the SeedHammer touchscreen, which has no screen reader, and the offline computer cannot engrave.
  - Fix: say so plainly on the step-1 card ("ms1 engraving needs a sighted helper you trust with the seed, or wait for <feature>"), rather than claiming every sitting has a screen-reader route.
- **R6-M9. A Jade-using creator cannot finish step 3 until the PIN-server decision** (§4.3 L165-173, §14 item 3).
  - Problem: a freshly generated Jade seed needs its PIN set against a PIN server to persist, but §14 item 5's prerequisites do not list item 3.
  - Fix: add it to item 5, or make the step-1 card refuse Jade as a seed-making device until item 3 is closed.
- **R6-M10. The existing-seed entropy question needs "I don't know"** (L319-320).
  - Problem: a seed of unknown origin is the riskiest case.
  - Fix: three answers. "Don't know" is refused like "yes".
- **R6-M11. A holder's own run should read their seed from its ms1 plate** (L427-432).
  - Problem: typed from a signer, the run never proves that the holder's plate exists or is right. Nobody else verifies a holder's plate.
  - Fix: the holder plan requires the seed read from the plate (§4.6.6), the same as the creator's rehearsal.
- **R6-M12. What to do with the check sheet after step 9** (L289-297).
  - Problem: it holds 20 characters of a funded address and of the spending wallet. An indexer recovers both addresses from that, and with them the balances. The sheet is also needed for later address checks.
  - Fix: tell the user to keep it with the creator's own kit; the kit notes say what it is; the abandon list includes it.
- **R6-M13. Load-schedule order** (L344-348, L337-338).
  - Problem: replacing a Coldcard master after a clash ("wiped from its device") is a full Destroy Seed, which also erases any temporary seeds already on it.
  - Fix: the schedule makes every master seed first and temporary seeds last, and says why.
- **R6-M14. "Fewer than a quorum" counts whose devices?** (step 2, L626).
  - Problem: in a set with co-signers, the creator's devices alone may be fewer than the quorum while the set as a whole is fine.
  - Fix: count the quorum over the creator's devices plus holders' declared devices, and word the refusal accordingly.
- **R6-M15. An heir decades later may lack Refugium and `ms-cli`** (§4.6.6, kit notes).
  - Problem: no standing text makes the ms1 plate decodable without these tools. Coldcard's Import Codex32 is a trap (§4.6.3).
  - Fix: the kit notes add one line: "This ms1 plate is BIP-93 codex32 carrying BIP-39 entropy (16 or 32 bytes): any codex32 decoder plus BIP-39 gives the words; never import it as a codex32 master secret".

### Nit

- **R6-N1.** §9 L689 says the heir checks against "seat check:" lines, but mr1 names them "**seat key:**" lines (L6840) and `seat check` is the `sc:` value. Use "seat key:".
- **R6-N2.** The check-sheet address fragment: for `bc1q`/`tb1q`, 4 of the first 10 characters are fixed, so 20 characters carry about 80 bits, not 100. That is still ample. If the spec states a figure, state 80, or take the first 10 characters after the prefix.
- **R6-N3.** Step 8's "the device's own address view": Jade's address check is requested by the host. The tick still works, because Jade derives from its registered policy, but the guide should say "ask Jade to show index <i> of <wallet name>" rather than imply a menu.
- **R6-N4.** "This computer was lost" from a fresh install needs a synced node, and initial block download takes a day or more. For the race in (1), the screen should say an existing node or a temporary remote node (with §4.2's privacy warning) is acceptable.
