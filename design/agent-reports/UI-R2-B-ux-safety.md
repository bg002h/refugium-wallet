# R2 review, lens B (UX, safety, completeness): SPEC_ui_refugium_wallet.md draft 2

- **Spec:** `bg002h/refugium-wallet` `design/SPEC_ui_refugium_wallet.md` at `2cb9d22` (392 lines). "Lnn" means a line of that file.
- **Also read:**
  - R1 reports `design/agent-reports/UI-R1-A-facts.md` and `UI-R1-B-ux-safety.md`;
  - mr1 spec `mnemonic-refugium/design/SPEC_refugium_mr1.md`: §1a (L3446-3500), "Kits by role" (L6398-6440), "Unengraved sets" (L9305-9340), the tip check (L9875-9910), the closing checklist (L11005-11021) and `current` (L11989-12040);
  - team memory `refugium-ui-brainstorm.md`, `refugium-desktop-framework.md` and `MEMORY.md`.
- **Mockups:** not reviewed, as instructed.
- **Contrast:** computed with the WCAG 2.x relative-luminance formula.

**Answer:** Draft 2 is a large improvement. Every R1 Critical is addressed on the dashboard and in the wizard. One Critical gap remains, in the reminders. Several of the new steps (4, 7 and abandon) have no failure paths. Multi-party ceremonies and multiple networks are undefined, so a builder would have to guess.

---

## Part 1. R1 disposition (Critical and Important only)

### Lens A

| R1 id | Verdict | Notes |
|---|---|---|
| A-C1 per-UTXO `older()` | FIXED | D-2 (L232-239), D-3 (L242-244) and step 8 (L273) now carry relative locks. The reminder channel still cannot carry them: see B2-C1. The column status tags are undefined again: see B2-I11. |
| A-I1 crates, M0 | FIXED | L61-88. |
| A-I2 mainnet refused | FIXED | L92-96. The new band creates the network-mixing issue B2-I1. |
| A-I3 presets | FIXED | L266. |
| A-I4 lettered seed | FIXED | L268. Nit: Krux and Specter DIY are named, but they are not supported signers (B2-M8). |
| A-I5 12-word rule | FIXED | L268. |
| A-I6 hot wallet | FIXED | L267, L268, L273. |
| A-I7 extra plates mandatory | FIXED | L270-271. |
| A-I8 open-member guardrail | FIXED | L337-343. |
| A-I9 epoch 0 | PARTLY | Still *pending* at L208-212 and D9. Memory records that Brian ruled at 22:12 (Origin plus shield glyph, numeral n = mr epoch n). Fold the ruling before the plan (B2-M12). |
| A-I10 signer facts | PARTLY | Mostly right (L116-136). Missing: Coldcard needs Danger Zone > Testnet Mode for signet or testnet. That matters now because mainnet is refused, so the first journey runs on signet (B2-I5). |
| A-I11 inputs `create` requires | PARTLY | Keys (step 4), the sibling question, roles, slot table and history input are present. Two inputs are missing: where the tip `--height`/`--time` comes from while §10.1 asks the user to go offline, and any key route for a seat whose device is not at the creator's computer (B2-I2, B2-I12). |
| A-I12 set-level verify | FIXED | L271 and §8.1. |
| A-I13 setup definition | FIXED | L28-32. |
| A-I14 secret channels | FIXED | L140-143 and L331-333. The channel itself is pending, which is allowed. Passphrases are not covered (B2-I7). |

### Lens B

| R1 id | Verdict | Notes |
|---|---|---|
| B-C1 kits lack mk1 plates | FIXED | L270 and L305-307. |
| B-C2 `older()` on dashboard and step 8 | FIXED | Step 8 shows both limits. The calendar reminders cannot carry per-deposit openings: B2-C1. |
| B-C3 secret lifecycle | PARTLY | §10.1 covers memory, capture, the accessibility tree, IME, camera and the network check. Still missing: passphrases as secrets (B2-I7); backups and cloud sync of the encrypted file under the recommended persistence option, and §8.2's crash resume depending on that pending choice (B2-I8); secrets left on signers and in the hot wallet after abandon (B2-I6). |
| B-C4 gating | FIXED | §8.1. Requiring every kit verify can be impossible when a holder's seed is not on this computer (B2-I2). The step 8 wording is circular (B2-M6). |
| B-I1 extra-plate placement | FIXED | L270. |
| B-I2 seed sources | PARTLY | The three methods, letters and reuse are fixed. Not said: a **signer-made** seed must still enter this app (typed, or read back) to engrave its ms1 plate through §4.4's channel. R1 asked that "the screen says plainly that this happens". L268 gives no such text, so the "made on the signer" choice reads as if the seed never touches the computer. |
| B-I3 engraving | FIXED | §4.4, L271. Transport pending (allowed); blocker listed; failure table; destroy confirmation. |
| B-I4 loading and pre-flight | **FIX WRONG** | Loading is added (L268). The pre-flight (L269) creates an on-device registration with no lifecycle. It is an "or" with `md-signer-compat`, with no rule for which to use. It registers (0, 0), which may not be the member that step 8's `current` hands out. Nothing says whether step 7 keeps it, re-registers it or deletes it. §8.2's change and abandon rules leave it behind, and under Coldcard's first-match rule a stale policy with the same key origins is chosen first. It also uses up Jade's 16-registration cap. See B2-I3. |
| B-I5 registration | FIXED | §4.3, D-5. |
| B-I6 checklist, passphrases, rehearsal | FIXED | Steps 3 and 6, §8.1. How the app handles passphrases as secrets is B2-I7. |
| B-I7 node | FIXED | §4.2. New issues: network mixing (B2-I1) and the Core version and watch-wallet details (B2-M4). |
| B-I8 reminders and lead | PARTLY | A lead time and an `.ics` export are now defined. An `.ics` made before a deposit cannot hold that deposit's relative-lock opening, and nothing prompts a re-export (B2-C1). Its content is unspecified (B2-I10). |
| B-I9 move flow | FIXED | L253-255. |
| B-I10 several setups | FIXED | §12. |
| B-I11 recovery manual | FIXED | §11. The "secrets on no plate" wording is ambiguous: B2-I7. |
| B-I12 metadata | FIXED | §10.3, step 5. |
| B-I13 amber, ice, heir | FIXED | Amber is fixed. The new `heir` token is 1.02:1 against ice, so the heir and owner tile borders differ by hue alone (B2-M2). |
| B-I14 dates and numerals | PARTLY | Dates and amounts are fixed. The numeral mapping is still pending in the text though Brian has ruled (B2-M12). |
| B-I15 library API | FIXED | §4.1 table. |
| B-I16 resume, edit, abandon | PARTLY | §8.2 exists. Invalidation is too broad and is not driven by the library, a `verify_set` failure has no path (B2-I6), and crash resume assumes seeds were persisted, which is still pending (B2-I8). |
| B-I17 D-4 plate verification | PARTLY | Fixed for held and sealed plates. "Last verified" and any re-check interval are still undefined, so D-2's "unverified plate the user holds" either never fires or fires on a made-up interval (B2-M9). |
| B-I18 spending wallet | FIXED | L267-268, L273. |

---

## Part 2. New findings

### Critical

#### B2-C1. Calendar reminders cannot carry the per-deposit heir opening, so the 410-day heir path has no reminder

- **Where:** §11 Reminders (L365-368), step 8 (L273), D-2 (L232-239).
- **Problem:**
  - The `.ics` holds "every deadline minus the lead … and each deposit's relative-lock opening". A deposit's opening exists only after that deposit confirms.
  - The natural moment to export is the end of Create, at step 8, which is before any deposit. That export holds only the epoch deadlines.
  - The spec never asks for a fresh export after a deposit. The app is opened maybe once a decade, so the D-2 banner (L234-236) is never seen either.
  - On `3of5-2heirs`, heir 1 can then spend each deposit about 410 days after it confirms, with no reminder anywhere. This is R1's Critical class (B-C2 and A-C1): premature inheritance or theft.
  - mr's own `current` warning suggests "use a to-deadline row (§10) or refresh each UTXO within N days" (mr1 L12032). Guided never offers the first remedy.
- **Fix:**
  1. When the app first sees a deposit confirm on a member with an `older()` path, raise an amber item: "Add this deposit's deadline to your calendar". It offers a fresh `.ics` and a printable line for the deadline sheet. It stays amber until the user does one or dismisses it with a typed confirmation.
  2. The step-8 export and the printed sheet always include a **recurring** check-in reminder, every (shortest `older()` wait − lead), starting at the export date. Its text says: "If you deposited to <setup> since your last check, open Refugium or refresh those coins."
  3. Step 8 states the rule beside the address: "write the deposit date plus 410 days on your deadline sheet".
  4. In step 1, a preset with an `older()` heir path shows mr's alternative (a to-deadline row), worded by the library.

### Important

#### B2-I1. Networks can mix: one node, one global band, one total

- **Where:** §4.2 (L92-101), §6 footer (L224-225), D-1 (L230-231), §12.
- **Problem:**
  - Create offers mainnet, signet, testnet and regtest per setup. Node states include "wrong network for this setup", so setups on different networks can coexist.
  - The spec says "One node" and "a non-mainnet **app** shows a persistent band". It never says what happens with a signet rehearsal setup and a later mainnet setup in the same app.
  - Open questions: is there one band or two; does D-1's "total" add sBTC to BTC; is there one RPC connection or two? A Core node serves one chain per RPC port.
  - The creator's real path is exactly this: a signet rehearsal now, then mainnet after Q35.
- **Fix:**
  - One network per **profile**. Each profile has its own encrypted file, its own node connection and its own band.
  - Switching network means switching profile, from a start screen.
  - Totals, setups and `.ics` exports never cross profiles.
  - Give the band its own token, with its colour, and specify that it carries the network's name as text (B2-M3).

#### B2-I2. Seats whose seed is not on this computer: the multi-party ceremony is undefined

- **Where:** step 3 (L268), step 4 (L269, "over USB"), step 6 (L271, "a verify run per kit"), §8.1 (L277-280), §4.3 (L130-132).
- **Problem:**
  - mr allows a creator role that does not list every seed: "a seed the creator did not make or keep (an heir's seed made on the heir's own device, a co-signer's) is not listed" (mr1 L6420-6423).
  - For such a seat, the spec gives no route:
    - **Key export:** step 4 is USB only, and §4.3 says there is no air-gapped route at Pr. So the holder's device must be physically present, or there must be a key-record import, for example a typed mk1 string or file. Neither is stated.
    - **Engraving:** the ms1 plate is engraved by whom, and where? §4.4's channel assumes this app holds the string.
    - **Gating:** "every kit verify passes" (§8.1) cannot be met for a kit whose seed and passphrase the creator never holds. mr frames that verify as run by the holder "at their kit" (mr1 L9325-9328).
  - A builder would either block the wizard forever or quietly skip the gate.
- **Fix:**
  - Per seat, step 2 or 3 records "seed held here" or "seed held by its holder".
  - For a held-by-holder seat:
    - the holder brings the device to step 4, **or** the app imports a key record (mk1 string) and asks for an out-of-band fingerprint check;
    - the ms1 plate is the holder's job;
    - the kit verify becomes a checklist item the holder attests to, not a computed pass.
  - §8.1 must say which of these gate step 7 and which gate only the first deposit (step 8). Mr's checklist order puts kit verifies before "register the policy". State whether the UI keeps that order for remote kits.

#### B2-I3. The pre-flight registration has no lifecycle, and refusals have no path (B-I4 FIX WRONG)

- **Where:** step 4 (L269), step 7 (L272), §8.2 (L288-294), §4.3 (L117-118, L123-126).
- **Problem:**
  - **(a) Which check.** "Register member (0, 0) slot 0 … (or check it with `md-signer-compat`)" gives no rule for which one Guided uses.
  - **(b) The wrong member.** (0, 0) may not be the member that `current` picks at step 8, so the pre-flight can register a policy that is never used.
  - **(c) No lifecycle.** Nothing says whether step 7 adopts the pre-flight registration (a duplicate would be refused or doubled on the device), and §8.2 does not list it for deletion when the template, keys or seeds change, or on abandon.
    - On Coldcard, a stale policy with the same key origins is the **first match** on every route except named USB `stxn`.
    - On Jade, it uses up one of the 16 registrations across **all** setups.
  - **(d) No refusals.** There is no path for "device refuses the policy" in step 4 (back to step 1 or 2 with the device's reason), nor for a refusal in step 7 after 30 to 60 plates exist (for example a firmware change in between, or a Jade cap reached through another setup).
- **Fix:**
  - Guided registers the very member step 8 will hand out. The library computes it at step 4 with `current`, at the setup's lead.
  - Step 7 adopts that registration in its grid.
  - The registration is recorded under its `registration_name`.
  - §8.2's invalidation and abandon lists include "delete wallet <name> on <device>", with a per-device guide.
  - The step-4 pre-flight also counts the Jade registrations already recorded for other setups.
  - Add a step-7 refusal row: show the device's text, offer another signer model, and say plainly that no address will be offered until a quorum is registered.

#### B2-I4. Which members get registered over time, and how a later deposit gets an address

- **Where:** step 7 (L272), D-5 (L248-250), step 8 (L273), §6 sidebar (L223), §7.
- **Problem:**
  - Step 7's grid is "signer × member (slot 0 by default)". It does not say which **epochs**: only `current`'s answer, or every epoch in the horizon? The second runs into Jade's 16-registration cap and means dozens of on-device approvals.
  - After Create there is no **Receive** action anywhere. `handout` and `current` are used only in step 8. Step 8 is a wizard step, so the user cannot get a second address, or an address in a later epoch, which needs a new registration.
  - As time passes, `current` moves to a later epoch. The D-5 gap rule cannot fire for an epoch nobody has picked yet.
- **Fix:**
  - Specify that step 7 registers the member that step 8 will use (see B2-I3).
  - Add a **Receive** screen per setup, reached from Overview and Setups. It runs `current`, `handout`, the open-member guardrail and the registration check, and offers "Register this member on your signers" when the D-5 gap applies. It uses the same "Show on signer" before "Copy" rule.
  - Define D-5's gap against `current`'s member for each setup.

#### B2-I5. Step 4 key export has no failure paths, including the signet case the first user will hit

- **Where:** step 4 (L269), §4.3.
- **Problem:** The step must handle each of these, and no text exists for any of them:
  - device not found;
  - device locked;
  - Coldcard not on EDGE;
  - Coldcard not in Testnet Mode for signet or testnet. Mainnet is refused today, so this is the first journey's normal case; the device then exports at the wrong coin type or refuses;
  - Jade unable to reach its PIN server (pending);
  - the exported fingerprint or letter differs from step 3 (the wrong seed is loaded, or a passphrase was entered differently);
  - two seats returning the same key.
- **Fix:** Add a failure table to step 4. Each row gives the library's or device's text and a next action. The fingerprint-mismatch row says "the seed or passphrase on this device is not seed <L>; do not continue".

#### B2-I6. A failed `verify_set`, the invalidation scope, and abandon cleanup

- **Where:** step 6 (L271), §8.2 (L286-294).
- **Problem:**
  - **(a) No failure path for `verify_set`.** If `verify_set`, an extra-plate rehearsal or a kit verify fails after many plates are engraved, nothing says what happens. The failure could be a wrong seat map, a plate engraved from the wrong line, or the wrong passphrase.
  - **(b) Invalidation is too broad.** "Any change to the template, roles, seats or seeds … invalidates the plates", but plates depend on different inputs:
    - an ms1 plate depends only on its seed;
    - an mk1 plate depends on seed, passphrase and seat path;
    - the card depends on everything.
    Destroying good ms1 plates handles live secrets for no reason. A builder computing "the plates to destroy" by hand will get it wrong one way or the other.
  - **(c) Abandon misses copies outside the app.** "Discards secrets … keeps nothing" ignores the seeds the user already loaded onto signers (step 3), the hot child loaded into a phone wallet, any pre-flight or step-7 registration, printed kit sheets, any `.ics` export, and the watch-only wallet in Core.
- **Fix:**
  - `verify_set` (library) returns the failing seats and plates. The UI maps them to "re-engrave plate X (destroy the old one)" or "back to step 4: the card is wrong".
  - The plates to destroy come from a library function over the change. Add it to §4.1's API table.
  - Abandon lists every outside copy, each with a guide: wipe seed <L> from <device> unless you will reuse it, delete the hot wallet, delete wallet <name>, shred the kit sheets, remove the calendar events, unload the Core wallet.

#### B2-I7. BIP-39 passphrases are secrets, but no rule covers them

- **Where:** step 3 (L268, "A BIP-39 passphrase per seed"), §10.1 (L316-333), §10.3 (L347-356), §11 (L361, "secrets on no plate (passphrases, PINs)").
- **Problem:**
  - The app needs each passphrase to compute fingerprints and xpubs (steps 4 and 6, `verify_set`, the hot child, which "depends on its parent's passphrase").
  - §10.1's rules say "secrets" generically, but §10.3's pending choice covers only "seeds", so a builder may store passphrases in the encrypted file indefinitely.
  - §11's "secrets on no plate (passphrases, PINs)" could be read as printing them.
- **Fix:**
  - State that passphrases are secrets under every §10.1 rule, and are kept and deleted exactly like seeds (§10.3's decision).
  - The Recovery manual and every printed page name only that a passphrase or PIN exists and whose memory or note holds it, **never its value**.
  - The passphrase entry field is masked, with a reveal toggle and confirmation by re-entry. Spellcheck is off.

#### B2-I8. The seeds-between-sittings decision is framed with incomplete risks, and §8.2 already depends on it

- **Where:** §10.3 (L352-356), §8.2 (L291-292).
- **Problem:**
  - **(a) The decision card omits backups.** The recommended option keeps every seed of the set, heirs' included, in a file on an online computer. The card names only "deleting is not secure erasure on an SSD". It omits:
    - backup snapshots (Time Machine, Windows File History);
    - cloud-synced folders (OneDrive Known Folder Move, iCloud Desktop & Documents);
    - the strength of a passphrase typed once a decade.
    These keep copies long after "deleted when step 6's checks pass".
  - **(b) §8.2 assumes the outcome.** "A crash or quit in step 6 resumes at the first plate not yet verified" is possible only under the recommended option. Under the memory-only option, a crash midway leaves engraved ms1 plates of seeds the app no longer has. The spec does not say that this must then be treated as an abandon.
- **Fix:**
  - Add the backup and sync risks to the decision card. If the option is kept, fix the file location: a non-synced application-data folder, excluded from Time Machine with the backup-exclusion attribute, and with the exclusion checked at startup. Set a passphrase strength floor.
  - Write §8.2's resume rule for both outcomes. Memory-only: after a crash in steps 3 to 6, the app treats the set as abandoned (B2-I6 list) and restarts at step 3.

#### B2-I9. No way to reopen a setup on a new computer or after a forgotten app passphrase

- **Where:** §10.3, §13 (L379, "Recovery journey … later"), §1.
- **Problem:**
  - Over a decade, the computer, the disk or the memory of the app passphrase will very likely be lost.
  - Every path back to the dashboard, deadlines and banner is in "Later". Even the creator, holding every plate, cannot rebuild the watch view in v1.
  - Funds are safe (`mr` exists), but the product's main promise, a dashboard that says what must happen before which deadline, fails exactly in the decade-later case. Nothing on screen tells the user that the encrypted file is not needed for recovery.
- **Fix:**
  - Bring a minimal **"Open a setup from its card"** into v1. It is watch-only: the `mr1` card strings plus the seats' keys from mk1 plates (public data only). It rebuilds the deadlines, the watch wallet and D-5, the latter as "unknown, re-check your signers".
  - The passphrase screen says: "Forgetting this passphrase loses names, places and records here, never funds: your plates restore everything."

#### B2-I10. The content of the `.ics` file and the deadline sheet is unspecified

- **Where:** §11 Reminders (L365-368).
- **Problem:** Calendar files are usually imported into a cloud calendar. Nothing forbids an event title such as "Heir 1 can spend 0.30000000 BTC of Family vault". Such a title would hand a third party amounts, heir structure, setup names and the fact that the user holds bitcoin.
- **Fix:**
  - Specify the event fields: a neutral title chosen by the user (default "Refugium check"), the date, and in the description only the height and the action ("open Refugium; move or refresh coins of setup <code>").
  - Never amounts, names, addresses, txids, "bitcoin", or "Kept at".
  - The export screen warns that calendar services read event text.
  - Apply the same rules to the printed deadline sheet.

#### B2-I11. Epoch status tags and "owner path" are undefined; D-2 nags on empty epochs

- **Where:** §5.3 (L191-192, "a status tag with icon (§7)"), D-2 (L233), D-3 (L240-244), D-5 and §8.1 (L248-250, L281-282).
- **Problem:**
  - **Tags.** §5.3 points to §7 for the column tags, but draft 2's §7 defines none. Draft 1's "Funded" tag is the one that hid A-C1. A builder will reinvent the tag set and its rules.
  - **D-2 condition.** D-2's first condition is "an epoch whose absolute lock opens inside the lead time", with no "funded". Every empty epoch passes through that window in turn, so the banner would always be amber.
  - **"Owner path."** The term is used in D-3 ("non-owner path"), D-5 and §8.1, but is undefined for 2-of-3 and 3-of-5, where no single owner exists.
- **Fix:**
  - Define the tag set: Empty; Funded; Refresh soon (a relative opening inside the lead); Move soon (an absolute opening inside the lead); Open (a non-owner path can spend now). Give each one's trigger, colour, icon and hatching.
  - Make D-2 "a **funded** epoch".
  - Define "owner path" as the path or paths the library marks as the signer quorum at slot 0, worded by mr.

#### B2-I12. Where the tip comes from, the offline request, and the tip check of a decade-old binary

- **Where:** step 4 (L269, the mint), §10.1 (L327-330), §4.2 node states (L106-110), D-5 and step 8.
- **Problem:**
  - **Tip source.** `create` needs the tip `--height` and `--time`. The spec never names their source. §10.1 asks the user to disconnect the network in steps 3 and 6, and then the node falls into "tip older than 2 hours", where §4.2 shows no balances. Nothing says when to reconnect, or whether the mint (step 4) and step 8 accept that tip.
  - **Tip check.** mr's tip check refuses an honest tip on an old binary whose anchor is stale (mr1 L9887-9904). The app has no auto-update and is opened once a decade, so this refusal will happen. §4.2 has no state or text for it, and no route to mr's override with its warning.
- **Fix:**
  - The tip for `create` comes from the node's `getblockchaininfo` (`blocks`, `mediantime`) read once at step 4, with a fresh-tip requirement.
  - Steps 3 and 6 say "reconnect after this step"; step 7 rechecks the node state.
  - Add the node state "this app's tip anchor is old", with mr's texts, the advice to install a current release, and Advanced's override showing mr's scan warning.

### Minor

#### B2-M1. `control-edge` fails 3:1 on raised panels, and the focus ring on primary buttons is unspecified

- **Where:** §5.1 (L169), §5.5.
- **Problem:** Computed contrast:
  - `control-edge` `#4A6A95` against `panel` is 3.27:1 (passes);
  - against `panel-raised` `#12284A` it is **2.65:1** (fails);
  - against the `#0F2A4D` top glow it is **2.60:1** (fails).

  Selected cards and the current step contain inputs. Separately, the `ice` focus ring against a `frost` button is 1.50:1.
- **Fix:**
  - Add a `control-edge-raised` token of at least about `#5878A6`, and check it to 3:1 on `panel-raised`.
  - Specify a focus ring with a 2 px offset in `ground` colour, or a dark inner ring, on `frost` buttons.

#### B2-M2. The `heir` token separates heir tiles from owner tiles by hue only

- **Where:** §5.1 (L175), §5.3 (L195-196).
- **Problem:** Computed contrast:
  - `heir` `#C9B6F2` against `ice` `#7CC4FF` is **1.02:1**;
  - against `amber` it is 1.01:1;
  - on `panel` it is 9.88:1 (fine as text).

  Who holds which seed is safety information, and §5.1 says colour never carries a state alone.
- **Fix:** Give each role tile a glyph or text tag ("Heir", "Co-signer"). The dashed sealed outline already differs in shape, so keep it.

#### B2-M3. The network band and the unit names are underspecified

- **Where:** §4.2 (L95-96).
- **Problem:** The band has no token. Amber is reserved for action, and ice means "funded". Regtest's unit is not named ("tBTC"?).
- **Fix:** Add a `network` token (not amber, not ice, at least 4.5:1 for its text) and a units table: signet sBTC, testnet tBTC, regtest rBTC (or tBTC, stated).

#### B2-M4. The Core watch-only wallet is underspecified

- **Where:** §4.2 (L102-105).
- **Problem:** The spec does not state:
  - the minimum Core version (miniscript `wsh` and `tr` descriptors in descriptor wallets);
  - each descriptor's range. It must cover at least the heir's default scan range (0..999), so that the dashboard and an heir's scan agree;
  - the wallet's name in Core, which should be neutral and not reveal "Refugium" or the setup name;
  - the import-and-rescan state when a horizon holds hundreds of members;
  - that Core cannot encrypt a watch-only wallet, so balances and history sit in the clear beside the encrypted app file.
- **Fix:** State each item. Add the last one to the "cost stated once" text.

#### B2-M5. The lead time has no upper bound against the relative waits

- **Where:** §7 (L251-252).
- **Problem:** If the lead is at least the shortest `older()` wait (about 410 days), every deposit is amber at once, and mr warns "before your lead".
- **Fix:** Cap the editable lead below the shortest relative wait, or show mr's warning text in the lead editor and in step 8.

#### B2-M6. Step 8's gating wording is circular

- **Where:** §8.1 (L281-282), step 8.
- **Problem:** "Offers an address only … after the first 'Show on signer' is confirmed" cannot happen, because "Show on signer" needs the address first.
- **Fix:** Reword: "the address is shown on the signer first; Copy and the on-screen text unlock after the user confirms the two match".

#### B2-M7. The hot child is "shown once" with no retry

- **Where:** step 3 (L268).
- **Problem:** If loading into the phone fails, the words are gone. The words can still be derived while the parent is in memory.
- **Fix:** Allow re-display until step 3 ends, under the §10.1 rules. Derive and store the child's xpub, fingerprint and the four first addresses before the words are discarded.

#### B2-M8. Krux and Specter DIY are named as seed makers but are not supported signers

- **Where:** step 3 (L268) and §4.3 (L119, "Other devices are later").
- **Problem:** A seed made there must then be typed into a Coldcard or Jade, which is one more device that has seen it.
- **Fix:** Say this on screen, or leave these devices out of v1's guide.

#### B2-M9. Plate re-verification is undefined

- **Where:** D-4 (L245-247) and D-2 (L237).
- **Problem:** No "last verified", no re-check interval and no re-check flow exist, so "an unverified plate the user holds" never occurs after Create.
- **Fix:** Define the re-check flow, which reuses step 6's read-back and checks, and an optional interval (*default*: none, so no amber nag).

#### B2-M10. Printing kit sheets carries no spool warning

- **Where:** step 6 (L271) compared with §11 (L363-364).
- **Problem:** The print-spool warning and the no-names rule appear only for Recovery manual pages.
- **Fix:** One §10 rule for every printed or exported page: no names, no "Kept at", no secrets, and a spool warning.

#### B2-M11. The local-state encryption details are open

- **Where:** §10.3 (L349-351).
- **Problem:** The spec does not give the Argon2id parameters, the passphrase strength floor, when the passphrase is asked for (each launch?), or an auto-lock timeout.
- **Fix:** State them, or name the plan as their owner.

#### B2-M12. The epoch numeral ruling is made but not folded

- **Where:** D9 (L46), §5.4 (L208-212), §14 Q3.
- **Problem:** Memory records Brian's ruling of 2026-10-04 22:12 (Origin plus shield glyph, numeral n = mr epoch n). The spec still says *pending*.
- **Fix:** Fold the ruling and drop open question 3.

### Nit

- **B2-N1.** D-2's example "Epoch 3" (L235) uses Arabic numerals in on-screen text, while D9 says numerals are Roman. Write "Epoch III (mr epoch 3)".
- **B2-N2.** `text-muted` has two values (L171) with no rule for which is used where.
- **B2-N3.** The `.ics` holds "every deadline minus the lead" (L366). Add a second event at the deadline itself, so a missed lead reminder still leaves one.

---

R1 disposition: fixed 27 / partly 9 / not fixed 0 / fix wrong 1
New C/I/M/N = 1/12/12/3
