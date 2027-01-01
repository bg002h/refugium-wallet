# Changelog

## Unreleased

Merged on `main` since the `mr-gui-v0.1.0-alpha.1` tag (`git log --first-parent`);
the crates still take version 0.1.0-alpha.1.

- The code for Bitcoin's main network is in, and switched off: this version still
  runs on signet and testnet4 only. A saved Restore draft or finished Refugium now
  names its network on signet too, and one that names none is not opened. Send
  refuses an address of another network by itself.
- In Create you can give one person several keys on a spending path. You
  can keep three seeds in different places and spend with any two, for
  example. The kit for that person lists the seeds together.
- Create shows when one root controls several keys. If every way to spend
  from a refuge needs all of one person's keys, Create warns that losing
  even one seed can put the money out of reach unless you can recover it
  from a seed plate or a root plate.
- Create refuses a path that lets an heir spend alone straight away, even
  when it takes two or more of the heir's keys. Give the path a wait or a
  date. One path can have at most 16 keys and one Refugium at most 16 seeds.
- Packages: a `.deb`, an `.AppImage` and a `.tar.gz` for Linux and a `.zip` for
  Windows are built by the flake (`.#release-linux`, `.#release-windows`), each
  with every licence text and the caution of the README. None is published yet.
- The `.deb` and the `.tar.gz` also hold `mr-sitting` and `mr-finalize-sitting`,
  the tested pair that makes the seeds on an offline Linux computer. The guide
  for an offline computer says where to find it: in the Linux `.tar.gz`.
- The README says where to download the packages and how to check them with our
  release key.
- The page for every person says how to get Refugium Wallet and how to check the
  file with our release key, which is printed there. Pages printed before do not.
- `mr-gui --version` of a Nix build names the commit it was built from, no
  longer `(unknown)`.
- No trace between runs. The app makes no watch wallet in Bitcoin Core any more: it
  reads the blocks itself and keeps what it finds in the save file only. It needs
  Bitcoin Core 29.0 or newer, unpruned, on every network, and works with Core 32. The
  first reading of a Refugium can take minutes to hours; later ones read the new blocks
  only. Without a save file every run reads from the start.
- The config folder keeps `cookie-paths` and `app-settings` only. The Open dialog no
  longer starts with the last file. The app asks for the sitting folder, asks where a
  signing device's registration file goes, no longer opens the printed restore page in
  the browser, and empties the clipboard when it ends if that still holds the last text
  copied with a "Copy" button.
- If you used an earlier test version, delete by hand what it left. In Bitcoin Core: the
  wallets whose names begin with `watch-` (`bitcoin-cli listwalletdir` names them; run
  `bitcoin-cli unloadwallet "<name>"` for each loaded one, then delete its folder in the
  node's `wallets` folder, never while it is loaded). In the config folder (README):
  `scan-records`, `scan-records.lock`, `grid-settings`, `last-save-path` and any device
  registration file. Beside your save files: folders that end in `-sitting`, but only
  when that sitting is finished and the wallet has read its result, which the folder holds
  until then. The list of explained Refugia in `app-settings` goes at the next change of a
  setting. Lines in Core's `debug.log` that name such a wallet stay until you delete that
  file while Core is stopped.
- Restore and the kits read key plates whose path is in the short form.
- Restore: a month typed, or a code 1 read, that asks for blocks from before the
  earliest one Bitcoin Core scanned for the wallet now always gets the offer to
  rescan the chain: after a scan from the floor, from a month or from a birth, after
  "Scan again from block" and "Nothing is missing", and on a wallet opened again.
  Before, Watch scanned nothing older and said nothing.
- Bitcoin Core 32: Send, "Refresh the wait", "Move forward" and the move-in build
  their PSBT again. Core 32 makes a version 2 PSBT unless asked for version 0, and
  the wallet reads version 0, so each of them ended with `Bitcoin Core answered
  decodepsbt with an error: HTTP 200.` The wallet now asks for version 0 from Core
  32.0 on. Core 31 and earlier get the same request as before.
- Cards that hold keys, made by an earlier build, do not read any more (`md1 field
  0x02 is not one this release reads`), and earlier builds do not read the new ones.
  Make such a card again with `mr upgrade` from the new `md1`. A later card of such a
  set: then run its `mr create` command again, with the new card in place of the old
  one. Cards without keys do not change.
- Create: `mr` refuses a wallet whose set ends before the tip plus 10 years (two
  dates about a year or more apart can do this), and the page now offers a box to
  accept that. The tick holds only for the words the box showed: when a later Mint
  would give other words, it makes no card and offers the box again, unticked.
- Create: the tick for a seed that can spend alone and is also a key of a multisig
  covers only the seeds its box named: when another seed joins them, no card is made
  and the box is offered again, unticked.
- Create, the offline sitting: the approval page asks for `mr`'s consents on the
  policy (the set's end, the order of paths, a seed that can spend alone and is
  also a key of a multisig) before the sitting, with `mr`'s refusal and its box,
  and writes no approval without the tick. A refusal that no box accepts is shown
  there too, and no approval is written.
- A wallet with a wait that somebody else can spend from now (a second path of its
  policy is open at any time) no longer says "Plenty of time". Its page lists "Who
  can spend, and from when", as the page of a wallet without a wait does, and the
  sentences on the wait name whose wait it is instead of "your heirs". So do the
  dashboard's cells, the Receive picker, a variant's notice, Send's change block
  and the review of Refresh the wait and Move forward.
- Create: the taproot presets (`owner-heir-tr`, `2of3-heir-tr`, `3of5-2heirs-tr`)
  show greyed at the Advanced level and cannot be chosen, because Send cannot yet
  pay from a taproot wallet. A saved draft that names one opens and says so.
- The wallet and the recovery drill use the same revision of
  mnemonic-refugium (`86b24a47`). The wallet links `mk-codec` 0.10.0.
  Earlier `mr-codec` revisions included `93643997` on 2026-11-05
  and `c1cd4f4f` at `mr` 0.1.0-alpha.8.
- Key plates (mk1) are of card format version 1: a plate that Create makes
  carries the 4-byte name of each wallet its key signs in, or names none. An
  mk1 plate of format 0 is refused, and `mk` 0.24.0 or newer makes the plates
  that the kit notes print. Restore compares the plates once every key is
  there. If they name another wallet than the keys make, it stops: "These key
  plates are not of one Refugium. A plate of another wallet may be among
  them." If they name none, it warns: "These key plates name no wallet.
  Compare the first two addresses with ones you know."
- Create refuses a key that gives the fingerprint of its own xpub as its
  master fingerprint, and "What mr printed" now says, for each seat it has
  not checked against a seed, that nothing checked the fingerprint its key
  gives. A card an earlier build made can declare a wrong fingerprint for a
  seat; the `mr` 0.1.0-alpha.8 changelog says how to check a card before a
  deposit.
- The kit notes' "lost or stolen" section is corrected by `mr`
  0.1.0-alpha.8: it says `EMERGENCY` when whoever holds the lost item can
  spend alone at an opening and the whole wallet cannot be swept with the
  seeds held now.
- A setup that an earlier build of the wallet saved after making its card
  cannot be continued in Create, on any network, because the kit notes name
  the `mr` version and have changed. Nothing is written, and Restore still
  opens it.
- The kit notes' lines for making a lost card again are corrected by `mr`
  0.1.0-alpha.7. For a setup with a phone wallet, a kit that does not hold the
  seed the phone's key comes from now says that only a person with that seed
  can make the same card again.
- The signing-device instructions that run `mr-sitting child` now say to add
  `--passphrase-exact` when the root's passphrase begins or ends with a space
  or a tab.
- Restore step 5 no longer says "mr checked the Refugium plate, the key plates
  and every seat." when something you gave was compared with nothing (a key
  plate at a seat this Refugium does not use, a seat check of another Refugium)
  or when only the Refugium plate was given. It says so in amber and shows mr's
  lines that name what was not compared, as Receive and Create's finish do;
  watching goes on as before. When seat checks are missing too, the same lines
  show, and step 5 no longer says that mr checked the key plates when it did not
  compare one of them. A warning that both of step 5's mr calls print is shown
  once.
- Restore step 5 says that every key plate was checked only when a key plate or
  key record of every seat was compared. A Refugium plate that carries its keys
  passes mr's check without them; step 5 then says so in amber, names the seats
  whose plates were not checked, and steps 3 and 5 get no mark.
- Create step 1: the slot table pressed after a preset card is the one the
  Refugium is made with. Before, "classic" showed as chosen and the shapes file
  still said `slots none`. A line under the pills names your own refuges, which
  keep their own slot table.
- The dashboard's and the wallet screen's opening dates no longer move later
  when Continue or Receive reads a later block than the last Recheck balance.
- Create: a spending path's row says that the creator alone meets the threshold
  when their own drawn or brought key and the seeds grown from their root are
  enough. It counted only the grown seeds.
- Kits: a new list for another card keeps a kit marked lost and a seal found
  open, for everyone who has one of those seeds, and so still refuses a new kit.
  A mark that fits nobody is shown on the list. "Packed" and "given" stay only
  for a person with the very same seeds. After an opened seal nothing of an
  unpacked kit can be checked or packed until the coins have moved.
- Kits: with two seeds of one letter, packing asks the backup box for a plate
  with the same words, for each seed. It asked by a seat number that is on no
  plate.
- Send asks "Who will sign?" in a wallet with an heir whose money must rest. Under
  her answer Send takes only the sums that have rested long enough, says from which
  block the others can be paid, and builds a payment she can sign alone. Today's
  payment is chosen from the start and is unchanged.
- The page printed for an heir no longer sends her to commands typed into Bitcoin
  Core. Its steps use the words on the screens, and name how the signed payment is
  finished and sent. An heir of a taproot wallet gets no page, because Send does not
  work for that wallet.
- Every open wallet's page, also after Restore, has the card "The policy for a signing
  device": mr's text for that wallet and epoch, to show, to copy, or to save as the file
  a Coldcard with EDGE firmware imports. Before, an heir had to type it from paper.
- Kits: an heir's page prints where to get the program,
  https://github.com/bg002h/refugium-wallet, as plain text on one line. A release
  build therefore makes heirs' pages; before, it refused them all for want of an
  address.
- Create's Build my own entry: its refuges and the spending-path menu, seeds and
  letters (step 4) and backup kits (step 6). A preset gives one person several
  roles and pre-fills its People rows.
- Create steps 6 to 9: Engrave is an engraving workflow (a kit payload plan for
  the SeedHammer, its Payload Digest to compare, a tick per card), then the
  closing sitting, Register signers and First address, the ready note, a
  first-open explainer ("How Refugium works") and hover definitions.
- The offline Sitting hand-off: Create exports a plan, starts `mr-sitting sit` in
  a terminal (or shows the command to copy) and mints from the hand-back it
  writes; the phone wallet (hot card) and the closing check. The separate Sitting
  build of mr-gui is removed.
- The offline approval keeps its chain reference: the height and median time come
  from the synced node (shown as a date, with their source) or are typed and
  checked against it, a typed pair that does not fit the node asks "Is this a typing
  mistake?", an approval keeps its own tip and locks until the creator sets it aside
  (with a notice that backups from it cannot then be imported), edits at steps 1 to 3
  no longer delete it, the creator recovery photo is its own status and marks no
  plate, and a preset heir's deadline is refused at or before the tip and warned
  within 144 blocks of it.
- Save and load: Create and Restore work is kept in password-sealed save files
  (Argon2id, XChaCha20-Poly1305), one Refugium per file, with Save as, an item
  list, Close and Delete, the last file the Open dialog starts with, and warnings
  for a synced folder and a weak password. Opening a minted, unengraved Refugium
  asks first.
- The v1 screen set in a new shell (the wallet screen, Receive, Send and their
  actions), the grid as the dashboard's body, a three-panel "How Refugium works"
  on Start, and the wallet screen's variant notice with "Move them into this
  wallet".
- Send shows the actual fee rate (sat/vB), keeps change in the From member's
  refuge and withholds a Review whose coins a Refresh no longer lists; Receive
  warns for a card minted with no open file.
- A text field refuses and clears an over-long value (past 200, 4,096 or 16,384
  characters by field); a password field takes at most 100 characters.
- The message for a password that does not open a save file says that a damaged
  file and a file from a newer version give the same message. The unused part of
  a save file is divided in another way; its size does not change, and older
  files open.
- A save file that holds a private key, in any item, record or name, is not
  opened and is not changed, and the Open dialog says why. No save writes a
  whole private key to a file.
- Send refuses, under Pay to, an address type this version does not know (witness
  version 2 and up, or a version 1 address that is not taproot's).
- An epoch that reads open before any date on its label is reached no longer says
  it opened to the heirs: the wallet screen, the dashboard grid and its banners,
  and Send's change block name a date as past only once it is.
- Refresh's Details row no longer says the epoch opened at a block that has not
  arrived when the heirs' path opened by its calendar date; it names the date.
- Restore's Check with a card and no key plate now says to type the key plates'
  mk1 strings at step 3, in place of a refusal naming command-line flags.
- Where Create shows its result check without the approve page, the note under
  it now gives the whole `mr-sitting restore-sheet` command, with `--network` and
  `--photo`, and what to do with no sheet.
- On Create's approve page, the result check now says what to do when it does
  not match: "If it does not match, do not press it: copy the result again."

## refugium-wallet [0.1.0-alpha.1] — 2026-11-04

Pre-release; not v0.1.0. The workspace crates (`mr-gui`, `refugium-node`,
`refugium-view`) take version 0.1.0-alpha.1.

- The wallet links `mr-codec` at `eddde265` (pinned in `Cargo.lock`), not at the
  mr 0.1.0-alpha.1 release of mnemonic-refugium.
- The connected signet round supports public setup creation, restore/watch,
  balance, receive and unsigned PSBT export (see README status).
