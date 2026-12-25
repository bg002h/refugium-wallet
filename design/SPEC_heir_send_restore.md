# SPEC: Send for an heir with a waiting time, and the wallet's policy for a signing device

Status: reviewed (two rounds, 0 Critical, 0 Important), mended at the build, 2026-12-24. Author: Claude Opus 5.6 (`claude-opus-5-6`). Base: origin/main 4edf66c6.
Class B (funds path). Every holder text here is PROPOSED until the coordinator has walked section 11 with Brian.

Brian decided on 2026-12-24 that both parts are built before the first release that makes heir kits. Earlier, on
2026-12-08, he decided that the holder picks the path in Send. Section 10 holds the questions and his answers of
2026-12-24.

Names used here:
- **W**: a waiting time in blocks, the number in `older(W)`.
- **rest heir**: a person whose one key alone spends money of a wallet once that money has rested W blocks.
- **rested**: a coin with W or more confirmations.
- **opening block** of a coin: the block that confirmed it, plus W. It is the first block the rest heir's payment of that
  coin can be in.
- **the page**: the kit page printed for an heir (`SPEC_kits_slice1_v0_1.md`, below "the kit spec").

## 1. What changes for the holder

1. Send asks "Who will sign?" when the wallet has a rest heir. The first answer is today's payment and is chosen. The
   second is the rest heir alone. It takes only rested money and says when the rest opens.
2. The rest heir's payment is one she can sign alone, and Bitcoin Core accepts it as soon as it is signed.
3. Every open wallet's page has a card with that wallet's policy for a signing device: show, copy, save as a file.
4. The page no longer sends a rest heir to commands typed into Bitcoin Core. Its steps use the words on the screens.
5. A date heir's page changes in the same places: the policy file, and how the signed payment is sent.

Unchanged: the owner's and the co-signers' payment, byte for byte; the date heir's payment; "Move forward" and "Refresh
the wait"; Refugium Wallet still signs nothing and sends nothing.

## 2. Facts this rests on

### 2.1 Run on Bitcoin Core 31.1, regtest

Probe of 2026-12-24, wallet `wsh(or_d(thresh(3,five keys),or_i(and_v(v:pkh(@5),older(20)),and_v(v:pkh(@6),after(H)))))`
unless noted. The PSBTs came from `walletcreatefundedpsbt` with `sequence` given for each input.

| # | What | Result |
|---|---|---|
| P2 | the PSBT asked with `sequence` 20, `locktime` 0 | sequence 20, locktime 0, version 2 |
| P3 | the rest heir alone signs it, `finalizepsbt` | complete |
| P4, P5 | that payment at 1 and at 19 confirmations | refused: `non-BIP68-final` |
| P6 | at 20 confirmations | accepted |
| P7 | two coins, 20 and 1 confirmations, one payment | refused: `non-BIP68-final` |
| P8 | three co-signers sign the P2 PSBT instead, coin rested | accepted |
| P9 | the date heir signs the P2 PSBT | cannot complete |
| P10 | co-signers, `sequence` 20, a coin with 1 confirmation | refused |
| P11, P12 | the rest heir signs with `sequence` 19, or today's 0xfffffffd | cannot complete |
| P13 | with a change output | accepted |
| P14, P15 | the tip block undone (19 confirmations), then back | refused, then accepted |
| P17 | `locktime` H and `sequence` 20 together | both heirs' forms accepted |
| M1, M2 | `older(65535)`: `sequence` 65535 | the heir signs alone; refused before the wait |
| S, T | the same with one owner, and with 2-of-3 | refused at 19, accepted at 20 |
| S4, T4 | the coin was moved elsewhere first | refused: `bad-txns-inputs-missingorspent` |
| F | ESTATE of the tests (`older(144)`), one coin, fee rate 2.000 | fee 402 sat; signed by the heir 174 vB, by three co-signers 200 vB |

Not run: acceptance after 65,535 blocks, a real Coldcard, Bitcoin Core's window.

### 2.2 Read in source, not run on a device

- **SeedHammer** does not sign (`seedhammer/gui/transaction.go`: "NOTHING HERE SIGNS, BUILDS OR BROADCASTS").
- **Coldcard** is the one signer of v1 (`SPEC_ui_refugium_wallet.md` 4.3), and needs EDGE firmware. In Edge at
  825ab7d7:
  - `shared/miniscript.py` 306-329: `older` takes 1 to 65535 blocks. So every W a card can hold in blocks is accepted.
  - `shared/psbt.py` 848-870: it shows a note on the waiting time. It does not check whether the money has rested.
  - `shared/psbt.py` 3579-3587: it signs a miniscript payment but does not finish it ("left to the host"). What comes
    back is a signed PSBT, not a payment ready to send.
  - `shared/wallet.py` 541-547: it imports a JSON file with `name`, `desc_template` and `keys_info`
    (`design/c69-registration-form-facts.md`). Menu: Settings > Multisig/Miniscript > Import. Each wallet there has
    "Sign PSBT".
- **Bitcoin Core 31.1's window** finishes such a PSBT and sends it: File > "Load PSBT from file…"
  (`src/qt/bitcoingui.cpp` 326), then "Broadcast Tx" (`src/qt/forms/psbtoperationsdialog.ui` 102). The window calls
  `FinalizePSBT`, the function behind the `finalizepsbt` command of P3.

So the page's words "send it with the device's own program" give a Coldcard heir no step she can do. Section 6 changes
them for both kinds of heir.

## 3. Part A: Send for a rest heir

### 3.1 Which wallets have a rest path

A From wallet has the **rest path W** when all of this holds:
1. every one of its `descriptor`s begins `wsh(`;
2. a path of it spends at any time;
3. one key alone satisfies the policy at age W, with every absolute lock, every time-based wait and every hash counted
   as closed;
4. that key alone does not satisfy it at age 0, and W is the smallest block count for which 3 holds for that key;
5. the set of such W is the same in every descriptor of the wallet.

W runs over the block waits in the policy, 1 to 65535. A wallet can have more than one. A co-signer's own key with a
waiting time counts. Work it out from the miniscript (`at_age`, `relative_timelocks`), never from the label or the word
heir.

Not a rest path, and so not offered: a wait in time units; a wait together with a height (Create's secondary heir); a
group of heirs; a taproot wallet, for which Send is off already.

Why time units stay out: whether such a coin has rested depends on the median time of the block before it, which
`listunspent` does not give. No preset makes one. The page is not made for such an heir (KP-54).

### 3.2 The chooser

Under the From card, before Pay to, and only when the wallet has a rest path: T-RP-01 and one line with a round button
for each choice.

- **Choice 1**, chosen at every opening of Send: today's payment (T-RP-02, or T-RP-03 when the heir's path of 12.3 is
  reached at the tip of Balance's latest read).
- **One choice for each W**, smallest first (T-RP-04).

Why not less. An automatic pick has to guess who signs. If it guessed the rest heir, the co-signers could no longer pay
with young money (P10). If it guessed the co-signers, the rest heir could not sign (P12). One PSBT cannot serve both.
Why not more. A list of all paths would show the holder ways that need no choice: every other path of a slice 1 kit is
served by choice 1.

**Under a rest choice**, whether chosen or not, from Balance's latest read:
1. T-RP-05 when at least one coin has rested, else T-RP-06.
2. One T-RP-07 for each opening block ahead, earliest first, coins of the same opening block added up. After ten such
   lines, one T-RP-08 for all the others.

Unconfirmed coins are not named here: the wallet page names them. With no rested coin the choice is shown but cannot be
chosen, and T-RP-06 is its reason, spoken with it.

A coin counts as rested when its confirmations are W or more. Its opening block is tip − confirmations + 1 + W.

### 3.3 The fields under a rest choice

- **Amount**: the most is the rested sum, not the confirmed sum. The refusal keeps its words, with the rested sum.
- The tick box reads T-RP-09 in place of "Send everything from this wallet".
- **Pay to**: an address of this Refugium shows T-RP-15 in place of "This address belongs to this Refugium."
  The address can be of any wallet of the Refugium, also of one with other waits or with only a date, so the text names no
  number.
- Fee rate, the seed rule, the sentences that must be typed before Build, and where change goes: as today.

Changing the choice drops the Review and the PSBT, as a change to any field does. It keeps Pay to, Amount, the tick and
the Fee rate, and checks Amount again against the new sum.

**What stays chosen.** Only the holder changes the choice, with one exception: another From wallet sets choice 1 again.
A Balance read never moves it. When a later read leaves a chosen rest choice with no rested coin (blocks undone, coins
moved), that line stays chosen, "Build PSBT" is off with T-RP-06 as its reason, and what 3.7 says of the Review holds.
Moving to choice 1 by itself would build a payment the heir cannot sign. A wallet with no confirmed coin is not in From,
as today.

### 3.4 Build under a rest choice

The same calls in the same order. The differences:
1. `inputs`: every output of the From wallet with **W or more confirmations** in Build's own `listunspent`, each as
   `{"txid","vout","sequence":W}`.
2. `locktime`: 0, also when a date heir's lock is reached.
3. When no such output is left: Build stops before `walletcreatefundedpsbt` and the state is T-RP-06, with Build's tip
   and list. When Build's list holds no output of the From wallet with 1 or more confirmations, there is no block to name:
   Build stops there too and the state is T-RP-13. When they add up to less than Amount: Amount's refusal with that sum,
   as today.
4. The bytes check demands sequence **exactly W on every input** and `locktime` 0. Under choice 1 it demands 0xfffffffd
   on every input, as today. The demanded value is what the holder chose, handed to the check. The check never accepts
   "one of the two". Under a rest choice it also demands transaction version **2** (BIP 68 and BIP 112: in version 1 no
   waiting time counts, and the heir cannot sign alone, though the co-signers can).

"Move forward" and "Refresh the wait" always demand 0xfffffffd.

W below 0xfffffffe leaves the payment replaceable, so the `replaceable` option stays true.

### 3.5 The Review under a rest choice

Order of the lines: inputs, outputs, fee, fee warning, T-RP-11 when there is change, T-RP-10.

- **Fee.** The rate is planned as in 12.3, for the smallest form that can sign, with age W and no height. Co-signers can
  sign the same PSBT (P8), and their form has another size: 200 vB against the heir's 174 in Estate, 126 against 135
  with one owner. So the form with "<typed> to <rate> sat/vB, by the path that signs" is used whenever the rate is above
  the typed one.
- **T-RP-11** stands whenever there is change. Unlike a date, the wait always starts again. It names every waiting time
  that T-RP-10 names, since each of those heirs can sign. With more than one it is T-RP-11b.
- The date heir's change line never shows: she cannot sign this PSBT (P9).
- **T-RP-10 names every waiting time that can sign.** A sequence of W also opens every shorter wait. So `<rests>` is one
  "by an heir whose money must rest <W' text>, alone" for each W' of the wallet's rest choices that is at most W,
  smallest first, joined by ", or ". With one rest heir that is the one choice made. A group of keys whose own wait is
  at most W can sign too, though it gets no choice (section 12). Each such wait follows the heirs in the same list as
  T-RP-10b.

### 3.6 The Review under choice 1 in a wallet with a rest path

One more line, T-RP-12, right before "Not signed". It is there because choice 1 is chosen from the start, and a rest
heir who missed the question would find out only on her device. Her own line can be off (nothing rested for it), so the
text covers both cases.

### 3.7 Between Build and the payment

| What happens | What the holder sees |
|---|---|
| a young coin comes to W confirmations after Build | nothing changes in the PSBT; the lines of 3.2 follow the next Balance read; build again to take it in |
| a later Balance read finds an input with fewer than W confirmations (blocks undone) | the Review and Save stay, with T-RP-14 above them; it goes when a later read finds W again |
| a later Balance read does not find an input as confirmed | today's text ("Balance's latest read no longer shows every coin ...") |
| the owner or the co-signers move a coin first | the same text here; on the network the heir's payment is refused (S4). The coin rests again from its new block |
| the owner "refreshes the wait" | the same: every coin restarts. That is what the wait is for |
| the owner lives and the heir pays rested money | allowed by the wallet's rule; the page says when she can, and this spec adds no gate |
| the signed payment is sent too early after undone blocks | Bitcoin Core refuses with `non-BIP68-final`; nothing is lost, the same file works later (P14, P15) |
| the heir's date in the same wallet is reached | choice 1 serves the date heir, the rest choice the rest heir |

### 3.8 Save

Under a rest choice the default name is T-RP-16. Two saved files of one wallet are then told apart. Otherwise as today.

## 4. Part B: the policy card

### 4.1 Where

A card over the full width on the wallet's page, below "This wallet's actions" and above Receive. It is on every open
wallet, for every preset, epoch and way of opening it (Restore, Create, a saved file). An heir opens her Refugium by
Restore and lands on this page, so nothing is added to Restore itself. The walk "Set up a signing device" stays as it is.

### 4.2 What it holds, in this order

1. T-DP-01, the heading.
2. T-DP-02, with this wallet's title line.
3. The buttons T-DP-03 "Show the policy", "Copy", "Save as a file…".
4. When shown: the policy text, in the fixed-width face, selectable.
5. T-DP-04, the file and the Coldcard.
6. T-DP-05, other devices.
7. T-DP-06, privacy.
8. T-DP-08, when a coin of this wallet and epoch lies in another variant.

### 4.3 The text

Exactly what `mr member --for-spend --as policy` prints on standard output for this wallet, this epoch and slot 0, at
the tip of Balance's latest read. It is the same text as item 5 of the page. The request is the one the page makes
(`kits/page.rs`, `member`), one function for both, so that they cannot differ.

"Copy" puts that text on the clipboard by Receive's rule: kept out of the clipboard history, cleared after 60 seconds.

### 4.4 The file

- Name: `<first 8 of the set id>-r<k>e<e>s0.json`. Form: the pretty-printed JSON object with `name`, `desc_template`
  and `keys_info`, by the same code as Create's registration file.
- It goes through a save dialog, asks before it replaces a file, and is written private (mode 600).
- After it: T-DP-07.

The file is for a Coldcard with EDGE firmware only. For every other device the text is there to copy, and the card says
that nobody has tried it.

### 4.5 When it cannot

| Case | What stands there |
|---|---|
| Balance shows no amounts | the three buttons are off, with Balance's text as the reason |
| `mr` refuses | "Show the policy" shows `mr`'s line; "Copy" and "Save as a file…" are off with the same line |
| a key has no fingerprint | the text shows with `mr`'s heading "policy (for display only: never register it on a signer):"; "Save as a file…" is off with `mr`'s warning; "Copy" works |
| no epoch takes deposits any more | the policy is made all the same (`accept_deadline`, as on the page) |
| the save fails | "Not saved: <the system's reason>." and the dialog stays |

### 4.6 What it reveals

Public keys only: no seed, no words, no passphrase. Nobody can spend with it. Whoever has it can work out every address
of this wallet in this epoch, and so see every sum. T-DP-06 says so.

### 4.7 An old page and newer money

Each epoch is a wallet of its own to a device, since its dates differ. The page holds the policies up to the last epoch
known when it was printed. Money that came later stands on a later line in Refugium Wallet, and that line's page has its
own policy. So she never needs the program `mr` for it. The waiting time W is the same in every epoch: only dates move.

A Coldcard takes the first wallet that fits when several hold the same keys. So the texts say to start from that
wallet's own "Sign PSBT".

## 5. Holder texts (all PROPOSED)

`<W text>` is mr's own form ("65,535 blocks (409 to 501 days)"). `<when H>` is `format::when(H, tip)` ("block 402,000,
estimated between 2028-03-01 and 2028-05-20"). Sums are written as Send writes them ("0.30000000 sBTC"). `<parts>` is
filled as in "Not signed" today ("3-of-5"), joined by " or ".

| Id | Where | Text |
|---|---|---|
| T-RP-01 | chooser heading | Who will sign? |
| T-RP-02 | choice 1 | Those who can spend at any time: <parts> |
| T-RP-03 | choice 1, date reached | Those who can spend at any time: <parts>, or the heir whose lock at block <h> is reached |
| T-RP-04 | rest choice | An heir whose money must rest <W text>, alone |
| T-RP-05 | under it | Rested long enough: <count> of <all> sums, <sum> sBTC. |
| T-RP-06 | under it, none rested; also Build | No sum has rested long enough yet. The first one can be paid from <when H>. |
| T-RP-07 | under it | <sum> sBTC rests until <when H>. |
| T-RP-08 | under it, more than ten | <count> more sums, <sum> sBTC together, rest longer. The last one rests until <when H>. |
| T-RP-09 | tick box | Send everything that has rested |
| T-RP-10 | Review | Not signed. This PSBT can be signed <rests>, or by a path that spends at any time: <parts>. Refugium Wallet cannot sign or broadcast in this version. |
| T-RP-10b | Review, in <rests>, a group whose wait is over | by several together, after the money has rested <W text> |
| T-RP-11 | Review, change | If you sign as the heir whose money must rest <W text>: the change, <sum> sBTC, starts to rest again when this payment confirms. You cannot spend it alone for <W text> from then. To keep it within your reach, do not save this PSBT: put an address of a new wallet that is only yours in Pay to, tick "Send everything that has rested" and build again. |
| T-RP-11b | Review, change, more than one waiting time can sign | If you sign as an heir whose money must rest <W text>, or <W text>: the change, <sum> sBTC, starts to rest again when this payment confirms. You cannot spend it alone until it has rested that long again. To keep it within your reach, do not save this PSBT: put an address of a new wallet that is only yours in Pay to, tick "Send everything that has rested" and build again. |
| T-RP-12 | Review, choice 1 | An heir whose money must rest cannot sign this PSBT alone. If you are that heir, do not save it: find the line with your waiting time under "Who will sign?". If you can choose it, choose it and build again. If it is off, no sum has rested long enough yet, and the line says from when you can pay. |
| T-RP-13 | Build, no confirmed coin | This wallet holds no confirmed money now. Nothing was built. |
| T-RP-14 | above the Review | Bitcoin Core undid blocks after this PSBT was built: not every sum it spends has rested long enough now. Bitcoin Core refuses this payment before <when H>. After that the same PSBT works. |
| T-RP-15 | Pay to | This address belongs to this Refugium. Money you pay there follows the rules of the wallet it goes to: a waiting time there starts from the beginning, and a date there that has not come still holds. To have the money for yourself, pay an address of a new wallet that is only yours. |
| T-RP-16 | save name | unsigned-rested-<W>-blocks.psbt |
| T-DP-01 | card heading | The policy for a signing device |
| T-DP-02 | card | A signing device must hold this wallet's policy before it signs a payment from it. Every wallet and every epoch has its own. This one is for <title line>. |
| T-DP-03 | buttons | Show the policy / Hide the policy; Copy; Save as a file… |
| T-DP-04 | card | The file is for a Coldcard with EDGE firmware. On the Coldcard choose Settings, Multisig/Miniscript, Import. Compare the keys it shows with the policy here before you accept. |
| T-DP-05 | card | For another signing device, copy the policy. Refugium Wallet has not been tried with one. |
| T-DP-06 | card | The policy holds public keys only: nobody can spend with it. Whoever has it can see every address and every sum of this wallet. Keep it as private as a bank statement. |
| T-DP-07 | after saving | Saved to <path>. When the device has the policy, delete this file, also from the memory card. |
| T-DP-08 | card | This wallet also holds money in variant <s>. This policy is not for that money. |

One sum: T-RP-05 reads "1 of 1 sums"; T-RP-08 with one sum left is not used: an eleventh line stands as T-RP-07.
In T-RP-14, H is the latest opening block among the inputs.

## 6. The printed page

The screens decide, and the page changes to match. Kit spec 8.1, 8.2 and 8.4, and `refugium-words/src/kits_page.rs`.

**K1. Restore's name.** No button on Start is called "Restore": it is "Open a Refugium from its plates". In TO LOOK,
"choose Restore" becomes "choose "Open a Refugium from its plates"". In step 3 of the date and the rest block, "Choose
Restore" becomes "Choose "Open a Refugium from its plates"". This changes the cover of every person.

**K2. The rest block**, steps 5 to the end. The words before step 5 stay, with K1. For Hal:

> 5. In Refugium Wallet open the wallet and choose Send. Under "Who will sign?" choose "An heir whose money must rest 65,535 blocks (409 to 501 days), alone". Tick "Send everything that has rested", and pay an address of your own new wallet. Never send only a part: what you leave behind starts to rest again. 6. Under "Fee rate" type how many satoshis you pay for each vB: websites about Bitcoin show the number for today. Press "Build PSBT" and read what it shows, then press "Save unsigned PSBT…". Refugium Wallet saves the payment as a file. It does not sign it or send it. On the page of the same wallet, under "The policy for a signing device", save the policy as a file and import it on your signing device. If that device is a Coldcard, it needs EDGE firmware. Then sign the payment there: on a Coldcard, choose Settings, Multisig/Miniscript, the name of that policy, Sign PSBT. 7. Send the signed payment with the program Bitcoin Core: in its File menu choose "Load PSBT from file…", then press "Broadcast Tx". 8. Do the same for every wallet and every line that shows money which has rested. Sums that have not rested long enough stay where they are. Come back for them.

With several waiting times the quoted choices of step 5 stand one after another, joined by " or ", smallest first, and
then ", as your line for that wallet above says". With other blocks on the cover, only the first words name the wallets
("FOR MONEY THAT MUST REST, in <w>."); step 5 is the same.

**K3. The date block.** Step 5 stays. Step 6 becomes the step 6 above, then the step 7 above; the old step 7 becomes
step 8 with its words unchanged.

**K4. CV-21** becomes: "The policy of <w> for a signing device, for money of epoch <e> (Refugium Wallet shows it as
<its title there>), printed on <day>. Refugium Wallet saves the same policy as a file, so that nobody has to type it.
Money that came in after that day can be in a later epoch: Refugium Wallet has the policy for that too. This is it in
print:" The parts about the notes and "or ask" go, on a page with CV-20 too.

**K5. Item 6 of the page and CV-22 go.** The page holds no commands for Bitcoin Core any more. mr's own kit notes, item
4, are unchanged and still hold a way without Refugium Wallet.

**K6. Kinds of path.** The page may promise only what Send does:
- **rest path**: one key of this person alone, its only lock one waiting time in blocks, in a wallet with an open path.
- In a taproot wallet a locked path is neither a date path nor a rest path. It is unwritten, and KP-54 stands: Send is
  off for taproot. Today's page would promise such an heir a Send that is greyed. Create at the Advanced level offers three
  such presets (`owner-heir-tr`, `2of3-heir-tr`, `3of5-2heirs-tr`), so this refusal is one a holder can meet.

**K7.** The paragraph "Send does not work for this person in this version" in kit spec 8.4, and the paragraph on the
number in "sequence", go.

## 7. Changes to SPEC_ui_refugium_wallet.md

| # | Place | Old | New |
|---|---|---|---|
| U1 | 12.3 Fields, after From | (none) | row "Who will sign?": "shown when the wallet has a rest path (`SPEC_heir_send_restore.md` 3.1); the choices and lines of 3.2 there; no refusal text" |
| U2 | 12.3 Fields, Amount | "at most From's confirmed sum" | "at most From's confirmed sum, or under a rest choice its rested sum" |
| U3 | 12.3 The call, `inputs` | "each as `{"txid", "vout"}` (*pending* MD23-11)" | add: "; under a rest choice W only those with W or more confirmations, each with `"sequence": W`" |
| U4 | 12.3 The call, `locktime` | "otherwise 0" | "otherwise, and under every rest choice, 0" |
| U5 | 12.3 The bytes check | "every input's sequence is 0xfffffffd (`replaceable` true)" | "every input's sequence is exactly the one asked for: W under a rest choice W, else 0xfffffffd (`replaceable` true); under a rest choice the transaction's version is 2" |
| U6 | 12.3 Review, rate | "that height, no other timelock" | "that height, under a rest choice the age W, no other timelock" |
| U7 | 12.3 Review, range | "or the `locktime` is a lock height, and that rate" | "or the `locktime` is a lock height, or a rest choice is made, and that rate" |
| U8 | 12.3 Review, end | (none) | "Under a rest choice, and under choice 1 in a wallet with a rest path: `SPEC_heir_send_restore.md` 3.5 and 3.6." |
| U9 | 12.3 Build, after the text on missing coins | (none) | "Under a rest choice, a later read that lists an input with fewer than W confirmations: T-RP-14, the Review stays." |
| U10 | 12.3 Save | "default name `unsigned.psbt`" | "default name `unsigned.psbt`, under a rest choice `unsigned-rested-<W>-blocks.psbt`" |
| U11 | MD23-14 | "every `older()` path stays (a) (`rw-send-rest-path`)." | "Amended 2026-12-24: (b) for a rest path as `SPEC_heir_send_restore.md` 3.1 defines it; every other `older()` path stays (a)." |
| U12 | 12.2 | (none) | "The policy card: `SPEC_heir_send_restore.md` section 4." |
| U13 | 12.3 Build, "Any later change to From, Pay to, Amount, "Send everything" or Fee rate" | (as quoted) | "Any later change to From, Who will sign?, Pay to, Amount, "Send everything" or Fee rate" |
| U14 | 12.3 Build, after "(otherwise disabled with the running job's line, §4.2.1)" | (none) | "; under a rest choice with no rested coin it is off with T-RP-06 as its reason" |
| U15 | 12.3 Build, after "Amount shows its refusal text with that sum." | (none) | "Under a rest choice W only the outputs with W or more confirmations count. When there is none, Build ends before `walletcreatefundedpsbt` with T-RP-06, or with T-RP-13 when `listunspent` holds no output of the From member with 1 or more confirmations." |

And in "Where it differs from plan A4" (line 2003): "for the quorum path only" becomes "for the paths §12.3 names".

## 8. Tests

### 8.1 New rows

Each is seen to fail first. The mutant is a change the row must catch. View rows use the kits' real family card (Estate,
W 65,535) at tip 331,300 unless they say otherwise.

| Row | Expected | Mutant |
|---|---|---|
| `rp_rest_paths` | ESTATE `[144]` in epoch 0 and 1; REAL ESTATE `[65535]`; solo and 2-of-3 with a date heir only `[]`; `and_v(v:pkh(@1),and_v(v:older(9),after(100)))` `[]`; `older(4194305)` `[]`; a group of two heirs `[]`; no any-time path `[]`; `tr(` `[]`; two heirs with 9 and 20 `[9,20]`; two descriptors that differ `[]` | after-lock counted as open; time wait counted; condition 5 dropped |
| `rp_chooser_shown_only_with_rest_path` | Estate: T-RP-01, two choices, choice 1 chosen; Family 2of3: no chooser | chooser on every wallet |
| `rp_chooser_lines` | coins of 65,535, 65,534 and 10 confirmations: "Rested long enough: 1 of 3 sums, ...", then opening blocks 331,302 and 396,826 in that order | `>` for `>=`; opening block without + 1 |
| `rp_chooser_many` | 12 opening blocks ahead: ten T-RP-07, one T-RP-08 "2 more sums"; 11 ahead: eleven T-RP-07 | limit of 10 left out |
| `rp_none_rested_not_choosable` | 65,534 confirmations: T-RP-06 with block 331,302, choice off | the choice left on |
| `rp_amount_is_the_rested_sum` | an Amount between the rested and the confirmed sum: refused with the rested sum; accepted under choice 1 | confirmed sum used |
| `rp_build_call` | request: only the rested coin, `"sequence":65535`, `locktime` 0, also with the date heir's height reached | sequence left out; young coin in; locktime H |
| `rp_build_none_left` | Build's list has only young coins: T-RP-06 with the earliest opening block; Build's list is empty, or holds only coins of another wallet: T-RP-13; each with no `walletcreatefundedpsbt` call | the call made; T-RP-06 with no block; the whole reply tested for emptiness |
| `rp_bytes_check_sequence` | rest choice: reply with 65,534, with 0xfffffffd, or with one of two inputs wrong, or with every sequence right and transaction version 1: T-VM-35, no PSBT; choice 1: reply with 65,535: T-VM-35 | check accepts either value; only the first input checked; version not checked |
| `rp_review_lines` | the order of 3.5, T-RP-10 last; with change T-RP-11 before it; without change none | T-RP-11 left out |
| `rp_review_names_every_rest_heir` | two heirs, waits 9 and 20, choice 20: "Not signed. This PSBT can be signed by an heir whose money must rest <9 text>, alone, or by an heir whose money must rest <20 text>, alone, or by a path that spends at any time: ..."; choice 9: the first heir only. With change: choice 20 gives T-RP-11b with the 9 text and the 20 text, choice 9 gives T-RP-11 with the 9 text | only the chosen wait named; every wait named; the smallest wait always |
| `rp_review_choice1_warns_rest_heir` | Estate, choice 1: T-RP-12 right before "Not signed"; the same T-RP-12 with only a coin of 65,534 confirmations, and the rest line is off with T-RP-06; Family 2of3: none | the line on every wallet, or on none |
| `rp_choice_change_drops_review` | Review gone, Save gone, Pay to, Amount and Fee rate kept | PSBT kept |
| `rp_choice_stays` | rest choice made, a later read with no rested coin: still that choice, Build off with T-RP-06; the next read with one: Build on; another From wallet: choice 1 | falls back to choice 1 on a read; kept over another From |
| `rp_undone_blocks` | later read with 65,534 for the input: T-RP-14 and Review; next read with 65,535: no T-RP-14 | Review dropped |
| `rp_own_address` | rest choice, an address of Estate and one of Family 2of3 (no waiting time): T-RP-15, the same words, no number of blocks; choice 1: today's text | the texts swapped; the From wallet's W named |
| `rp_save_name` | `unsigned-rested-65535-blocks.psbt`; choice 1 `unsigned.psbt` | one name for both |
| `rp_sweeps_unchanged` | Move forward and Refresh the wait on Estate: sequence 0xfffffffd asked and demanded | W taken there |
| `dp_card_text_is_the_pages` | the card's text for Estate, epoch 0, equals the text under CV-21 on Hal's page | another slot or epoch |
| `dp_file` | name `<id8>-r2e0s0.json`; the three keys and no other; equal to Create's file for the same wallet; mode 600 | another key order in `keys_info` |
| `dp_epoch` | epoch 1: another file name and another date in the template, the same `older(65535)` | epoch 0 always |
| `dp_off` | each row of 4.5 | file made without a fingerprint |
| `dp_no_secret` | text and file hold no `ms1`, `xprv` or `tprv` | (guard) |
| `kits_rest_needs_open_path_and_one_key` | no open path: Unwritten; two own keys needed: Unwritten; `tr(`: Unwritten for a date and for a wait | the old rule |
| `kits_page_quotes_the_screens` | every text in quotes in the date and rest blocks equals the constant its screen uses; the Bitcoin Core and Coldcard names are listed as outside words | a label changed on one side |
| `rp_screen`, `dp_screen` (mr-gui) | the chooser and the card in the window: choose, build, save; show, copy, save; at the three widths | (screen) |

### 8.2 Regtest rows, Bitcoin Core 31.1

In `tests/regtest_heir_send.rs`, wallet ESTATE (W 144). `EXPECT_310100` in `scripts/regtest.sh` goes from 29 to 34.

| Row | Expected |
|---|---|
| `regtest_rest_heir_pays` | one coin at 143 confirmations: choice off. At 144: build with T-RP-09, seat 5 alone signs, `testmempoolaccept` accepts, it confirms, the whole sum less the fee is at Pay to. The three co-signers can sign the same PSBT; seat 6 cannot. The Review's fee line for fee rate 2.000 is "Fee: 0.00000402 sBTC (2.000 to 2.310 sat/vB, by the path that signs)" |
| `regtest_rest_heir_young_coin_stays` | coins at 144 and 1: the payment has one input and is accepted; the second coin is still there |
| `regtest_rest_heir_undone_block` | built at 144, one block undone: refused `non-BIP68-final` and T-RP-14 after a read; block back: accepted |
| `regtest_rest_heir_change_and_moved` | part of the sum with change: accepted, T-RP-11 shown, the change has 1 confirmation and is not rested. Then a co-signers' payment moves a rested coin first: the heir's payment of it is refused, `bad-txns-inputs-missingorspent` (`testmempoolaccept`: `missing-inputs`) |
| `regtest_rest_two_heirs_and_a_date` | one owner, heirs of 9 and of 20 blocks, a date heir whose date is reached: choice 9 is signed by the first heir alone, choice 20 by either, today's payment by the date heir and by neither of them; choice 20 is mined in the block the screen named and in none before |

The date paths keep their rows (`regtest_heir_pays_solo`, `_2of3`, `_3of5`).

### 8.3 Tests that change

| Test | Change |
|---|---|
| `regtest_rest_heir_is_told_the_truth` | stays for choice 1; also asserts T-RP-12 |
| `kits_covers_golden` and every golden with "choose Restore" | K1; `cover_hal`, `cover_fay`, `cover_v2_fay`, `cover_v2b_bob`, `cover_v1c_bob`, `cover_v1h_bob`, `cover_two_bob` also K2 or K3 |
| `kits_covers.rs` 186-197 | Hal's page now holds "choose Send"; no page holds CV-22, `"sequence":65535`, `import.json` |
| `kits_paths_kinds` | the cases stay; the new row adds the narrower rule |
| the bytes-check row in `tests/send.rs` | gets the demanded sequence as an argument; its cases stay |
| Review rows on a wallet with a rest path (`send.rs`, `screens_plan.rs`) | one more line, T-RP-12 |
| kit spec T-31, build table row B, CV-21, CV-22 | as section 6 |

### 8.4 Build order

1. 3.1 and its row. 2. Build and the bytes check. 3. The chooser and the Review. 4. Regtest rows. 5. The policy card.
6. The page, last, so that it quotes constants that exist. Steps 1 to 4 and 6 are one pull request or land together: a
page must never promise a screen that a release does not have.

Rule to row: 3.1 `rp_rest_paths`; 3.2 the four chooser rows; 3.3 `rp_amount_*`, `rp_own_address`, `rp_choice_*` (also `rp_choice_stays`); 3.4
`rp_build_*`, `rp_bytes_*`, `rp_sweeps_*`; 3.5 and 3.6 `rp_review_*`; 3.7 `rp_undone_blocks` and the regtest rows; 3.8
`rp_save_name`; 4 the `dp_` rows; 6 `kits_`.

## 9. The four neighbours

| FOLLOWUPS line | In or out | Why |
|---|---|---|
| `rw-send-heir-custom-forms` | out | cards no preset makes; no slice 1 kit holds one. The chooser gives them a place later |
| `rw-send-heir-pays-own-refugium` | half in | the rest heir's half is one sentence in a text this spec writes anyway (T-RP-15). The date heir's half stays open: her page already says to pay her own new wallet |
| `kits3-unwritten-path-steps` | out | its people get no page (KP-54), so no page promises them anything |
| `kits2-hal-typing` | in | K2, K4 and K5 take the typing away; it closes with them |

Closed by this build: `rw-send-rest-path`, `rw-restore-shows-device-policy`, `kits2-hal-typing`.

## 10. Questions for Brian

Answered by Brian on 2026-12-24: 1 yes, ask who signs; 2 yes, allow a part; 3 yes, take them off; 4 yes, Core for now. Question 5 was not answered; built as recommended.

1. **The question "Who will sign?" in Send.** It shows only in a wallet with an heir who has a waiting time, and today's
   payment is chosen from the start. Recommended: yes, as written. The program cannot know who sits there, and a wrong
   guess makes a payment that somebody cannot sign.
2. **May that heir send only a part?** Recommended: yes, with the clear line that the rest starts to wait again. A
   refusal would also stop someone who has a good reason, and you prefer a warning to a refusal.
3. **Take the Bitcoin Core commands off the printed page?** Recommended: yes. Two ways on one page confuse, and typing
   commands is the hard way. mr's own notes behind the page still hold a way without Refugium Wallet.
4. **Sending the signed payment with Bitcoin Core's own window.** The Coldcard signs but does not finish the payment, and
   Refugium Wallet does not send. Recommended: the page names Bitcoin Core's two buttons now, and a Send button of our
   own waits for a later version. It would be the first time Refugium Wallet sends money.
5. **The policy card on every wallet, not only an heir's.** Recommended: every wallet. The program cannot know who is an
   heir, and a co-signer with a new device needs the same file.

## 11. The journey: Hal

Hal has the kit: a seed plate, cards, the printed page. Alice died. Estate 3of5 holds two sums. One has rested 70,000
blocks, the other 20,000. Bitcoin Core runs on his computer and is up to date. He bought a Coldcard and put EDGE
firmware on it.

| Step | What he does | What stands there | What else he can do |
|---|---|---|---|
| 1 | opens Refugium Wallet | Start: "Create a Refugium", "Open a Refugium from its plates", "Open saved work" | the page names the second one, word for word (K1) |
| 2 | presses "Open a Refugium from its plates", scans the squares | "Scan each QR code on your kit's wallet restore page, or type the string under it." Then Check, then "Watch this Refugium" | scan his seed plate: the screen refuses it and says so, as today |
| 3 | waits while Bitcoin Core looks through the chain, then presses "Open your Refugium" | the dashboard, with a line for ESTATE and its sums | no sums yet: Balance's own text says why |
| 4 | opens the wallet | its page: the sum, each deposit's wait, the actions, and the card "The policy for a signing device" | |
| 5 | presses Send | From: the wallet and its sum. Under it "Who will sign?" with "Those who can spend at any time: 3-of-5" chosen, and "An heir whose money must rest 65,535 blocks (409 to 501 days), alone". Under that: "Rested long enough: 1 of 2 sums, 0.30000000 sBTC." and "0.10000000 sBTC rests until block ..., estimated between ... and ..." | leave the first choice: the Review says he cannot sign it alone and which line to choose (T-RP-12) |
| 6 | chooses the heir's line, ticks "Send everything that has rested", pastes an address of his new wallet, gives a fee rate, presses "Build PSBT" | the Review: inputs 1, his address and sum, the fee, "Not signed. This PSBT can be signed by an heir whose money must rest 65,535 blocks (409 to 501 days), alone, or by ..." | type a smaller Amount: T-RP-11 says the change starts to rest again. Paste an address of Estate: T-RP-15 |
| 7 | presses "Save unsigned PSBT…" | `unsigned-rested-65535-blocks.psbt`, then "Saved to ..." | |
| 8 | goes back to the wallet, presses "Save as a file…" on the policy card | `<id8>-r2e0s0.json`, then "Saved to .... When the device has the policy, delete this file, also from the memory card." | skip it: the Coldcard does not know the wallet and does not sign; his page's step 6 names this |
| 9 | on the Coldcard: Settings, Multisig/Miniscript, Import | the wallet's name and keys; he compares and accepts | release firmware refuses; T-DP-04 and the page name EDGE |
| 10 | there: that name, "Sign PSBT", the payment file | the address, the sum, a note on the waiting time; a signed file comes back | |
| 11 | in Bitcoin Core: File, "Load PSBT from file…", the signed file, "Broadcast Tx" | "Transaction broadcast successfully! Transaction ID: ..." | load the unsigned file by mistake: "Broadcast Tx" is off and the window says inputs are unsigned |
| 12 | presses "Recheck balance" in Refugium Wallet | the first sum is gone; the second still rests, with its block and dates | come back then, and begin at step 5. The policy is on the device already |

Two things to ask at the walk: does Hal understand "Who will sign?" as a question about himself, and does he notice at
step 8 that the payment and the policy are two different files?

## 12. Not in this spec

Signing or sending inside Refugium Wallet; waits in time units; groups of heirs; taproot; policy files for other
devices; a test on a real Coldcard, which is owed before the release (it signs on the waiting-time path, and Bitcoin
Core's window finishes and sends the result).

## 13. WORDING rows

For `design/WORDING_REVIEW.md` of the mr repository after the merge. Source of all: this spec, status PROPOSED.

````
#### HSR-W1
- Spec: refugium-wallet design/SPEC_heir_send_restore.md, section 5, T-RP-01 to T-RP-09. Location: Send, under From.
- Issue: new texts; the question and the choices of who signs.
- Suggested: the texts of section 5.
- Source: section 3.2, status PROPOSED
#### HSR-W2
- Spec: the same, T-RP-10 to T-RP-16 with T-RP-11b. Location: Send: Build's result, Review, Pay to and the save dialog.
- Issue: new texts for the payment of an heir with a waiting time.
- Suggested: the texts of section 5.
- Source: sections 3.3 to 3.8, status PROPOSED
#### HSR-W3
- Spec: the same, T-DP-01 to T-DP-08. Location: the wallet's page, the policy card.
- Issue: new texts.
- Suggested: the texts of section 5.
- Source: section 4, status PROPOSED
#### HSR-W4
- Spec: SPEC_kits_slice1_v0_1.md 8.4, TO LOOK, the date block, the rest block, CV-21, CV-22. Location: the printed page.
- Issue: the page names a "Restore" button that Start does not have, sends an heir to commands, and has no step that
  finishes a payment signed on a Coldcard.
- Suggested: the texts of section 6.
- Source: section 6, status PROPOSED
````
