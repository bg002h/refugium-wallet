# UI spec draft 23: create and restore, author report

Author: Opus 5.5 (medium), 2026-10-19, per
`refugium-coordinator/coordinator/briefs/gui-ui-spec-create-restore-author.md`.
Branch `spec/ui-create-restore` from `origin/main` 7d26c09f. Spec commit 4aac2f02
(draft 22 to draft 23). Draft PR: https://github.com/bg002h/refugium-wallet/pull/20.
Not reviewed.

## What changed, by section

| Section | Change |
|---|---|
| Status block | Header "DRAFT 23 (2026-10-19)"; a draft 23 paragraph: scope, OUT list, "this round" defined, *pending* MD23-n marks |
| §4.1.1 (new) | The mr library API (API spec at 94757414): specified, not built; mapping of §4.1's table rows to `api::*` this round; calling convention (worker thread with `STACK_BYTES`, no cancel, `Network::Signet`); `ScriptedIo::new("")` as the `Io`; one rule for showing every `Outcome` (panel "What mr printed", stdout then `io.stderr()` then `outcome.stderr()`, codes 0/1/2/other); the flag legend for mr texts that name `--keys`, `--seat-check`, `--digest`, `--set-id`, `--seeds`, `mr repair` |
| §4.2.1 (new) | Node screen: fields, defaults (127.0.0.1, port 38332, cookie paths), nine ordered checks with state names and texts; tip = `blocks`/`mediantime`; where this differs from plan A1 and A4 |
| §4.6.1 | Re-baseline: `--from-md1` replaced by mr master's `mk encode … --policy-id-stub` lines (kitrun.rs:441, plates.rs:1073) |
| §6 | This round's start screen (three buttons, no profile picker, no lost-computer report) |
| §8.3 (new) | Create this round: steps 1 to 5, every seed holder-made with a typed key record; step-to-field table; role tokens not names; all 71 `CreateRequest` fields accounted for (script-checked); four consents; what step 4 and step 5 show from the `Outcome`; gating; save/print/close rule; worked example (bacon/zebra records, preset `none`: set id c28a084c0fcb06a1) |
| §8.4 (new) | Re-baseline table a63892c to 94757414: presets, privacy note, heir-1 note, to-deadline alternative, slot presets, 12-word rule, consent lines, guard-sweep line, seat-check line, digest line all unchanged; mk1 plate lines changed; every flag §8 names present |
| §10.3 | This round stores nothing; two user-chosen file writes (kit text, PSBT) |
| §12 | "Open a setup from its plates" bullet points to §12.1 to §12.3 |
| §12.1 (new) | Restore: six-step rail (Node, Card, Plates and key records, Seat checks, Check, Watch wallet); field rules; verify-then-export with a five-row state table; wallet `watch-<8 of set id>`: `listwallets`/`listwalletdir`/`loadwallet`/`createwallet`, `listdescriptors`, `importdescriptors` with mr's import object, progress, mr's rescan rule; journey decisions |
| §12.2 (new) | Balance (`getbalances` + per member from `listunspent` `parent_descs`), Receive at member (0, 0): first unused index from Core, `api::address`, compared with `deriveaddresses`; mr's trailer and the no-signer line |
| §12.3 (new) | Send: fields and refusals, change via `api::address --change` cross-checked, exact `walletcreatefundedpsbt` call, review, binary `.psbt` save; journey decisions |
| §14 | Item 14: the API build is draft 23's prerequisite |
| Must-decide (draft 23) (new) | MD23-1 to MD23-16 |

## Journey walk tables

Three journeys, walked step by step on the signet test wallets (bacon for seat @0,
zebra for seat @1). Columns: what the holder has in hand; what the screen does; what
else they might reasonably do; class; outcome. Only divergences whose wrong outcome
is worse than silence got spec text.

### Journey 1: create (preset owner-heir, Guided)

| Step | Has in hand | Screen does | They might also… | Class | Outcome (spec) |
|---|---|---|---|---|---|
| Start | Refugium, a signet node | three buttons | press Create with no node | default | wizard opens; only Mint waits for the node (§8.3 gating) |
| 1 | a choice of shape | preset cards with mr's descriptions | pick `-tr` in Guided | not our concern | Advanced only |
| 2 | names of owner and heir | rows: role, name, letters | type a name with a comma or space | not our concern | names never reach mr; tokens `creator`, `heir1` (§8.3) |
| 2 | — | sibling question | not know if other cards use these keys | documentation | §8 step 2's text; the attestation is a tick |
| 2 | — | spending-wallet toggle | look for it | documentation | not shown this round (§8.3 defaults) |
| 3 | two key records exported at m/270028'/1'/0' and /1' | one record field per seat | paste seed words or an ms1 string | refusal | §4.6.1 seed rule, field cleared |
| 3 | — | — | paste an mk1 plate | default | accepted (`--keys` takes plates) |
| 3 | — | — | paste a record from the wrong seat path | refusal | mr's code-1 text with the `--keys` legend |
| 3 | — | — | look for "generate seed" or dice | documentation | none exists (entropy rule, §8.3) |
| 4 | a synced node | Mint | press Mint while syncing | refusal | Mint disabled with the node state |
| 4 | — | `api::create` | get a consent refusal in Guided | refusal | mr's text + "Switch to Advanced to consent, or change the setup." |
| 4 | — | Minted: set id, digest, card, panel | close Refugium without saving | warning | close question (§8.3) |
| 4 | — | — | press Mint again | not our concern | same card (deterministic) |
| 5 | the minted card | kit lines and closing checklist verbatim | look for mk1 strings | documentation | "Make each mk1 plate's strings with the `mk encode` command shown, on the offline computer." |
| 5 | — | — | try step 6 | refusal | disabled: "Engraving, the closing sitting, signer registration and the first address are not part of this version." |
| 5 | — | — | edit step 2 after Minted | default | back to step 4, card cleared |

### Journey 2: restore (the holder has a kit and a node)

| Step | Has in hand | Screen does | They might also… | Class | Outcome (spec) |
|---|---|---|---|---|---|
| 1 | a signet node | auto-connect with defaults; Node screen on failure | node on mainnet / pruned / syncing / `-disablewallet` | refusal | §4.2.1 states 5, 9, 6, 8 with texts |
| 1 | — | — | cookie in a custom datadir | default | Cookie file field |
| 2 | the card plate, kit notes | Card strings, Card digest | type in capitals or with group spaces | default | accepted (checked: capitals pass `mr verify`) |
| 2 | — | — | type the set id in Card digest | refusal | mr's "…is this card's set id, not its digest…" + `--set-id` legend |
| 2 | — | — | mistype a character | refusal | mr's checksum text + "`mr repair`: not part of this version…" legend |
| 2 | — | — | paste an mk1 plate in Card strings | refusal | "Line n is not a card string…" |
| 3 | mk1 plates of the kit | Plate or key record entries | enter plates unbound, any order | default | mr seats them ("plate 1 → seat @0") |
| 3 | — | — | have only their own kit (no plate for their own seat) | refusal → documentation | export names the missing seat and where its plate is; a key record from their signer is accepted; verify then says "only filled" unless tied |
| 3 | — | — | type their seed words | refusal | seed rule |
| 4 | kit notes' seat-check lines | Seat check entries, parsed by `seatcheck::parse` | copy with "`--seat-check`" and backticks | default | stripped |
| 4 | — | — | give none | warning | "Checked, not every seat tied" (MD23-10) |
| 4 | — | — | give a wrong one | refusal | mr's key-half text |
| 5 | — | verify, then export | run with node not synced | refusal | Check disabled |
| 5 | — | — | wrong engraving's digest | refusal | "this is not that engraving" |
| 6 | — | wallet `watch-<8>`: load or create, import, progress, rescan rule | restored in an earlier session | default | reloaded, no re-import |
| 6 | — | — | a same-named wallet with private keys | refusal | "Wallet unusable" |
| 6 | — | — | close Refugium mid-scan | documentation | text: run Check again; Rescan on Balance |

### Journey 3: addresses, balance, unsigned PSBT

| Step | Has in hand | Screen does | They might also… | Class | Outcome (spec) |
|---|---|---|---|---|---|
| Balance | a watching wallet | confirmed/unconfirmed, per member | node falls behind | refusal | state text replaces amounts |
| Balance | — | — | see a difference with Core's total | documentation | "Bitcoin Core counts … outside these members." |
| Receive | — | member (0, 0), first unused index, `api::address` vs `deriveaddresses` | the two disagree | refusal | "Addresses disagree … Do not deposit" |
| Receive | — | address + mr's trailer + no-signer line | give it to two payers | documentation | "Shown until a payment to it arrives…" |
| Receive | — | — | expect a signer check | documentation | "This version cannot show it on a signer." (MD23-9) |
| Send | funds on member (0, 0) | From, Pay to, Amount, Fee rate | paste a mainnet address | refusal | `validateaddress` invalid on the signet node |
| Send | — | — | type fee 0.5 or 5000 | refusal | "Fee rate: from 1 to 1,000 sat/vB." (Core itself built a PSBT at 0.05 sat/vB in the regtest run) |
| Send | — | — | amount above the member's funds | refusal | Amount text; Core's refusal verbatim otherwise |
| Send | — | — | pay to this setup's own address | warning | "This address belongs to this setup." |
| Send | — | change via `api::address --change` | — | — | needed: without `changeAddress` Core refused ("Transaction needs a change address, but we can't generate it. Error: No bech32 addresses available.", regtest run below) |
| Save | the PSBT | binary `.psbt` | save twice / build again | documentation | "same coins" line |
| Save | — | — | expect signing or broadcast | documentation | "Not signed…" |

## Machine checks

All run 2026-10-19.

1. **mr citations** (`design/agent-reports/ui-spec-create-restore-cite-check.py`, run from the repo root): every
   `` `crates/…:L` `` in the spec resolved with `git show 94757414:<file>`:
   `mr citations: 39, misses: 0` (38 at the spec commit message, before the `CORE_RANGE` cite at export.rs:31 was made explicit; each cited line printed and read; three were wrong on
   the first run and fixed: export.rs 1182→1181, 1203→1202, 1204→1203).
2. **Quoted mr texts**: 17 quotes searched in the cited files at 94757414: 15 found
   verbatim; 2 are assembled at run time and were taken from mr's printed output
   instead ("`mr create` is deterministic", "(the default scan: e_hi at this tip and
   horizon)"), so they carry no file:line.
3. **Crates unchanged** between the GUI pin and the spec pin:
   `git diff --stat f8f8b786 94757414 -- crates` is empty; `mr --version` →
   `mr 0.1.0-dev (f8f8b786)`; the API is not built (`git ls-tree 94757414
   crates/mr-codec/src/` has no `api.rs`).
4. **CreateRequest coverage**: `CreateArgs` at 94757414 has 71 `pub` fields; the
   fields §8.3's steps set (14), the four consents and the defaults list name all 71,
   0 missing, 0 extra.
5. **Flags** §8 and §8.4 name: each found as a clap field or `long =` in
   `crates/mr-cli/src` at 94757414 (counts 1 to 12 each); `--from-md1` found 0 times
   (it is an `mk encode` flag: `mk 0.13.0 encode --help`), hence the §4.6.1 fix.
6. **Re-baseline**: `TEMPLATE_PRESETS`, `PRESET_PRIVACY`, the heir-1 note and the
   to-deadline warning are byte-identical between a63892c and 94757414 (the GUI's
   `wizard_texts` tests pin them and pass).
7. **Core RPC names** at v31.1 (`/scratch/code/bitcoin`, tag v31.1):
   `rpc misses: 0` for createwallet, loadwallet, listwalletdir, listwallets,
   importdescriptors, listdescriptors, getbalances, listunspent, getwalletinfo,
   rescanblockchain, walletcreatefundedpsbt, getreceivedbyaddress, getaddressinfo,
   deriveaddresses, decodepsbt, getblockchaininfo, getnetworkinfo, validateaddress,
   getblocktemplate. Signet RPC port 38332: `src/chainparamsbase.cpp` L50 at v31.1.
   `walletcreatefundedpsbt`'s arguments (`inputs`, `outputs`, `locktime`, `options`
   with `add_inputs`, `changeAddress`, `fee_rate`, `replaceable`,
   `subtractFeeFromOutputs`, `bip32derivs`) and `createwallet`'s
   (`disable_private_keys`, `blank`, `descriptors`, `load_on_startup`) read from
   31.1's `help`.
8. **The restore journey run on Core 31.1** (regtest, the release binary in
   `/scratch/code/shibboleth/.tmp/core-releases/31.1`): `mr export` of the API spec's
   restore set → 34 descriptors; `createwallet … disable_private_keys=true blank=true
   descriptors=true` → ok; `importdescriptors` (range [0,999], active false) → 34/34
   success, and again → 34/34 (idempotent); `deriveaddresses` index 0 →
   `bcrt1qpa9tgjmj…3tlsxs6glf`, the same witness program as `mr address`'s
   `tb1qpa9tgjmj…3tlstfsw2n`; funded 1.5 → `getbalances` `mine.trusted` 1.5;
   `listunspent` `parent_descs` = mr's descriptor with checksum `#pgrskta0`;
   `getreceivedbyaddress` 1.5 at index 0, 0 at index 1; `walletcreatefundedpsbt`
   without `changeAddress` → error -4 (quoted above); with it → PSBT with
   `witness_script`, 2 BIP32 derivations per input, `analyzepsbt` next "signer";
   inputs given with `add_inputs` false and too small → Core's "preselected coins"
   refusal (quoted in §12.3); send-everything with `subtractFeeFromOutputs` [0] →
   changepos -1; `createwallet` on an existing name → error -4; `unloadwallet`/
   `loadwallet` and `listwalletdir` as specified. The Guided set (preset `none`)
   verified, exported (2 descriptors) and gave the same addresses with `mr` at
   94757414's crates.
9. **The repo's own spec check**: `cargo nextest run --locked -p refugium-view`
   (its `wizard_texts` tests read the spec) → `92 tests run: 92 passed`.

## Must-decides (one line each)

- MD23-1 Where create's entropy enters: recommend (a) nowhere in Refugium, key records only, D13 kept.
- MD23-2 How create ends this round: recommend (a) steps 1 to 5, card minted, steps 6 to 9 disabled.
- MD23-3 Step 3's engraver gate with no creator-made seed: recommend (a) not asked.
- MD23-4 mk1 strings: recommend (a) show mr's `mk encode` lines; no GUI encoding.
- MD23-5 Storage without A5: recommend (a) nothing stored; Core keeps the watch wallet.
- MD23-6 Watch wallet name: recommend (a) `watch-` + first 8 of the set id.
- MD23-7 Receive member: recommend (a) member (0, 0) only; ask mr for `api::current` next.
- MD23-8 Receive index: recommend (a) first index 0..999 with nothing received, per Core.
- MD23-9 Address with no signer check: recommend (a) on signet show and allow Copy, amber.
- MD23-10 "verify: passed, but": recommend (a) allow watching, amber, repeated at Receive.
- MD23-11 Send inputs: recommend (a) every confirmed output of one member, `add_inputs` false.
- MD23-12 Fee rate: recommend (a) typed 1 to 1,000 sat/vB, no default.
- MD23-13 PSBT file form: recommend (a) BIP 174 binary `.psbt`.
- MD23-14 Spending path: recommend (a) the any-time path only (locktime 0).
- MD23-15 Change destination: recommend (a) member (0, 0)'s change chain, first unused index.
- MD23-16 Restore's "why" question: recommend (a) not asked this round.

## STOPs

None. No step of the design needs an RNG, salt or nonce: create takes no entropy in
Refugium (MD23-1), and every index or name is derived (first unused index, set id
prefix). MD23-1 is the one place the entropy rule and D13 meet; it is a must-decide,
not a STOP.

## Not covered

- The API itself is not built at 94757414 (§14 item 14): no draft 23 screen can be
  implemented before mnemonic-refugium's P0 to P6 merge and the GUI pin moves.
- Not walked or specified this round, by the brief: fold J text (left as is, including
  the §4.6.1 "this card does not name the spending wallet" kit-note text, which mr
  master does not print yet; it belongs to the spending wallet, not this round),
  signing, encrypted profiles, hardware, mainnet, the GUI plan update.
- Core 26.0 to 30.x behaviour of the RPCs was not run, only 31.1 (the plan's A1 runs
  26.0); `getbalances` and `walletcreatefundedpsbt` options were read from 31.1's help.
- A real signet node was not used (regtest stood in; the descriptors are network
  neutral `tpub`s and the witness programs match).
- The dashboard (§7 D-2 to D-5, epochs, deadlines, calendar) is not part of this
  round's Balance screen.
- Timelocked (heir) spending paths in PSBTs (MD23-14).
