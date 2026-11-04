**⚠ 1 Important: S1 is the open FIXED-excision stack (mr#142, #144, #146; toolkit#139), not new work, and U1 was already ruled. The staging note says that stack has landed. U1's recommendation contradicts that binding ruling.**
architect w14s2-staging: 21 answered; 0 prior rulings changed

Inputs: briefs/architect-standing.md; briefs/architect-w14s2-staging.md; rw `design/w14s2-staging` @793ec48
(W14S2_STAGING.md, W14S2_LEDGER.tsv, agent-reports/w14s2-staging-author.md); walk handoffs/w14s2-gui-walk.md.
mr spec: origin/master 6665e4cb (`git ls-remote` = local ref), cited "mr@6665:L"; mr#146 head afac5572, cited "mr@afac:L".
Machine checks run: `gh pr list` (mr, toolkit, rw); greps of both mr spec copies, rw spec and rw crates;
block-to-day arithmetic in python3 (values quoted in U11).

## The Important finding (applies to U1 and Q3)

STAGING.md "Out of scope" says the FIXED excision "mr#146 and toolkit#139" has landed. `gh pr list`: mr#142
(spec, "excise FIXED; W-LOUD refusal without override (W54, W70)"), #144 (plan) and #146 (build) are OPEN. toolkit#139 is OPEN.
mr master still has the flag, with 21 lines naming it. That stack already does all of S1 in mr:
- mr@afac:L16111-16134 refuses with exit 1 and no override, using W54's why.
- It drops the flag from `create`, `upgrade` and the typed request. A run given the flag gets exit 2.
- It adds "`upgrade` takes no root, so an `upgrade` whose creator holds no seat of a refuge is refused" and
  "The check reads the roles as given … list a seed whose plate the creator will hand over under the role of its holder".
- §15 items 3-5 (mr@afac:L36644-36660) list the same changes.
These are the coordinator's binding rulings architect-2026-11-03-fixed-excision.md 8(a)-(e) (L104-131). There, M4
measured an `upgrade` with `alice=creator:H` at exit 0. S1's rw half is empty: `grep -n 'W-LOUD\|accept.creator\|cannot.spend'`
over rw SPEC_ui and `crates/` finds no consent for the flag, only an unrelated test line, create_round.rs:2541.
Change: STAGING.md S1 becomes "land mr#142→#144→#146 and toolkit#139; rw bumps its mr-codec rev pin (Cargo.lock)". Move the
"landed" sentence to "in flight". Fold: yes (STAGING.md; ledger W54 specs column → "mr#142 stack; rw pin").

## 1. Rulings U1-U19

**U1 (W54). (a) `upgrade` refuses; it is not exempt. (b) The plate counts as the roles list it.** Overturns the author's recommendation.
The premise is wrong. mr@6665:L16136-16137 says "every **such** refuge of an `upgrade` is W-LOUD". "Such" means a refuge the
creator holds no seat of, and the check runs only "For a refuge that has none" (mr@6665:L16074-16075). So `upgrade` does
not refuse every refuge it handles. It refuses only a refuge none of whose seats the creator role lists, and
`--role alice=creator:H` admits it. Exempting `upgrade` would admit exactly the refuge W54 forbids. That is a
wrong result, so the exemption fails. (b) is ruling 8(e) as quoted above. In J5 the case does not arise, because the
creator holds E (W92). Spec text: none new, already in mr@afac:L16130-16134. Fold: STAGING.md only.

**U2 (W16): warn.** The wizard assigns a distinct letter to every seed (W57, W73/U7), so a shared letter arises only
when the holder edits letters (W7). mr already admits shared letters, which fingerprints tell apart (mr@6665:L187-190,
rule D relaxed). A refusal would be a new mr rule for no wrong result. The wizard warns: "Seeds of <name1> and <name2>
both have letter <L>. Refugium tells them apart by fingerprint, but a plate read by its letter alone could be taken
for the other. Choose a free letter for one of them." Fold: S5 spec.

**U3 (W6): ask, at the Seeds step, only for an independent seed another person holds. Default No.** Overturns the
author's recommendation. W6 is Brian's "yes" to asking. W23 voided J1's gift, not this question, which an independent
spouse seed raises in J5. The answer cannot be inferred: W65 covers only a key with no holder, and W66 only a grown
seed. It is not cosmetic either. Under 8(e), a kept copy means the creator role lists that letter, which changes the
creator's kit, the alone-spend table and W-LOUD. Text: "Will you keep a copy of <name>'s seed? A copy goes in your
kit and lets you spend wherever <name> can." Default No. The answer goes in the creator's journal (W6). Fold: S5;
ledger W6 → binding.

**U4 (W37/W75): the existing hot-seed sitting (rw §4.6.4).** It is already specified, with mr's parent rules
(it refuses a parent an heir lists, mr@6665:L243-247). A device-held xpub route would be new build for the same
seat. Fold: none.

**U5 (W57): allow a grown spouse or heir seed, grown from a root, with W47's warning.** mr already grows any seat's seed from a
root, and an heir's sheet names "each root-child seat's mk1 plate" (mr@6665:L20601). The `--hot-child` refusal
(L243-247) is about an heir regrowing the creator's hot seat, not this case. A seed grown from a *seat* seed
(`--grown <L>=<P>`) is mr's later stage 5a (mr@6665:L35191-35195). S5 must offer only root parents until that stage
ships, so S5 needs no mr §5c change. W47 text (rw §4.6.3): "<parent> grows <children>: anyone holding <parent>'s
plate can remake them, so keep it as safe as everything they can spend." Fold: STAGING.md S5 (drop the
conditional mr row).

**U6 (W60): signer entry is optional, and mr-gui builds no draw-entry helper.** W61 is Brian's later principle (least code, and the secret
stays off the computer). W64 shows that steering works only by typed words, which a signer completes. The routes are a signer
(SeedSigner "Calc 24th word", Coldcard Import Words), or mr's existing offline hand procedure and its final word
(W39). mr-gui names the letter's block and shows its 128 words with 7-bit numbers (W17). W60's helper choices
apply only if helpers are ever built. Fold: S5 spec.

**U7 (W73): adopt, amended.** The holder decides three things: people and roles (once), spending paths (per refuge),
and each seed's parentage and copy (W6, W48 and W57 bind: "Seeds step picks seeds and parents"). Derived and shown:
how many seeds, the seat letters, the seat-to-person map, and each refuge's template. The unamended proposal
("seeds … derived … never asked") would overrule W48. Fold: S4/S5 spec; ledger W73 → binding.

**U8 (W76/W78/W79): offer, do not pre-fill.** The plane shows Everyday, Middle and Vault. Each band offers
its choices, with Middle offering M1-M3. Any band may hold none or several refuges, up to mr's 8 shapes (mr@6665:L21702).
Showing no extra text is the smaller spec. Fold: S4.

**U9 (W81): the wizard's floor, and an mr warning.** The wizard's date control starts at 65,535 blocks past the Finish
tip, so no text is needed. mr warns when a path with after() and a heir role has after() − anchor < 65,535 blocks (or
< 39,321,000 s): "warning: refuge <k><q>, spending path <j>: its after() opens <n> blocks after the anchor, under
65,535, so it can open before an older() wait at mr's cap". The threshold is in blocks, because 455 days is
older()'s cap at 600 s, and mr prints it as 409 days at 540 s. A hand-built refuge is not wrong, which is why mr
warns rather than refuses. Fold: S2 (mr §6), S4.

**U10 (W82): warn, using W75's dominated-path warning, with no separate text.** When the same person is both heirs,
Bob's older(56,940) path dominates his after()∧older(65,535) path. W75's warning: "Spending path <j> never opens
first: spending path <i> lets the same people spend as soon or sooner. Move it to a refuge of its own, or remove it."
Fold: S4.

**U11 (W96): heights and blocks throughout, shown as mr prints them, with W22's warning.** Defaults (blocks; mr's
"after N days" at 540 s; 600 s):
- Alice 13,140 (82 d; 91.2 d)
- E 26,280 (164; 182.5)
- Bob 56,940 (355; 395.4)
- Carol older 65,535 (409; 455.1)
- Carol after = Finish tip + 105,120 (657; 730.0)
- Δ 52,560
mr keeps one Δ per lock kind (mr@6665:L12670-12672). Mixing an absolute with a relative lock is legal
(L12688). The boundary is computed in blocks (105,120 − 56,940 = 48,180), never from dates. W22 text:
"Dates are estimates: a block height can be reached earlier or later than the date shown." Fold: S2, S4.

**U12 (W97): Alice's delay is 13,140 blocks (3 months). Enforce the order in mr §6.** That is the only reading of "then
it's old(3months)" that keeps W97's order (Alice < E < Bob < Carol). Holders can edit it. mr §6 already has the
slot-0 reorder test (mr@6665:L25308-25312). The per-coin rule goes beside it: two paths whose order differs between a
coin deposited at the anchor and one deposited at the after() date is a warning. Text: "warning: refuge <k><q>:
spending path <j> opens before spending path <i> for a coin deposited at height <h> or later: give path <j> an
older() of at least <b> blocks to keep the order for every coin". The wizard's defaults never trigger it. Fold: S2.

**U13 (W100): texts as below. No separate per-coin late-deposit reminder.** W100's older(65,535) > 56,940 keeps
Bob before Carol on every coin. Per-coin liveness is the existing RefreshSoon tag ("A coin's relative-lock path opens
inside the lead", dashboard/mod.rs:34). It is still a fixture value (mod.rs:27), and S3 must make it real.
- Send: "Change goes to Epoch <n+1>." Toggle: "Keep the change in Epoch <n>".
- Receive: "These addresses are Epoch <n+1>'s." Button: "Show an Epoch <n> address".
- One reason line under both: "From <date> (height <h>), a coin left in Epoch <n> lets <secondary heir> spend
  sooner than the plan."
Fold: S3.

**U14 (W36): keep it now: warn below 13,140 blocks.** The W96 defaults do not move the floor. The order rule (U12)
already holds Bob above E and Alice when those paths exist, and the floor covers a refuge without them. Text: "<name>
can spend alone <N> days after each deposit or move (<b> blocks), under the suggested 13,140 blocks (about 3 months)."
Overturns the author's "re-check later". Fold: S4.

**U15 (W44): grade (a) in the S3 spec round.** (b) is an mr text fix at the normative §9 Q35 text, mr@6665:L34326-34329 ("Coldcard
(edge) … have no menu export at a custom path (USB or API only)"), and its §3 source. L455-456 is fold history and
stays. W64's Key Expression → Custom Path is source-only, so the fix says so. Fold: S3.

**U16 (W71 vs W89-W96): the later items govern.** "Emergency key" means E on the creator's path:
or(pk(A), and(pk(E), older(26,280))). W71's longest-timeout reading is parked with the presets. If a preset revives it, it takes another name (one
term, one meaning). Fold: S4 glossary line.

**U17 (W75): two seats of one seed.** This is mr's own remedy: "give each occurrence its own seat (two seats of one
seed are two keys under the path convention, §3)" (mr@6665:L28324-28326). Relaxing the refusal would break BIP 388
registration (same lines). Fold: none.

**U18 (W95/W100): yes. The wizard fixes Δ = 52,560 blocks and shows no Δ field.** The next boundary is Δ later, so reminders come
yearly. mr's floor (16,384, `--small-delta`) is unchanged (mr@6665:L12662-12677). Fold: S4.

**U19 (J2 note): no walk. Show mr's existing line, at the Refuges screen.** Overturns the placement. mr already prints
"spending path <j> of refuge <k> needs <m> keys, yet <name> alone can spend it: <reason>"
(mr@6665:L16278-16281). The people-and-roles step cannot show it, because seats are assigned on the Refuges screen
(W48). Fold: S4.

## 2. Supersession calls

- **W37 → W75: agree.** W75 makes "Alice alone, now" a refuge, which reverses "not a refuge". W37's carried divergence
  is U4.
- **W6 open: overturn → binding (S5)**, per U3. Brian said "yes", and W23 voided only the gift's basis (W4 → W23).
- **W32, W42, W49-W51 → W71: overturn → binding, stage `parked`.** W71's own words: "W32/W42/W49-W51's …
  reading is parked with the vault". The ledger gives that same reading as `parked` for W30, W33 and W46.
  "Superseded" would drop W51's owed FOLLOWUPS line for option (b). Ledger after the fold: binding 76, superseded 20.

## 3. Stage order

The order stands, with S1 redefined as landing the open stack (see the Important finding), and S2 after S1 has merged. S3 and S4
run in parallel, S5 follows S4, and S6 follows S4 and S5. U5 and U6 remove S5's conditional mr change, so S5 is rw plus the
manual only.

Counts: rulings 19 (+2 answers); recommendations overturned 5 (U1, U3, U7, U14, U19); supersession calls overturned 2 of 3; Critical 0, Important 1.
