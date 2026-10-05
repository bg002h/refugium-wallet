# UI spec review R41 (full adversarial review of DRAFT 22 at 132005f)

Scope: the whole of `design/SPEC_ui_refugium_wallet.md` (S) at 132005f (branch
claude/project-thread-rcj081), after the fold of R40, PLAN-R27's spec-side items, the
UI brainstorm ruling 2026-10-05 08:55Z and the Slint framework addendum's proposals.

Checked against:
- the framework addendum `design/SPEC_framework_slint.md` (F), read in full. It is
  unchanged since PR 3's head commit 12d81b1 (`git diff 12d81b1 HEAD` is empty for the
  file), and a8dd5f2 is the merge of PR 3 with 12d81b1 as its second parent, as S
  cites;
- the 06:36Z ruling on the addendum (`ruling-slint-addendum.md`, verbatim);
- the build plan `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` (P) at 132005f: S4 (Order,
  Resume, Accepted key, Codes and records, the outcome table, Done-when), A1, A9, A11,
  gate G, lane U, §9 item 1 and the Slint-addendum fold table;
- `UI-R40-review.md`, the previous round;
- the rulings 08:30Z and 08:35Z (verbatim in the scratchpad), and 08:55Z as the brief
  states it: (1) Retired can escalate to Condemned and never back; (2) windows count
  from the first session number issued; (3) the lost-sheet C3 reason is wording only;
  (4) the holder writes the CHIPID and id by hand on blank lines.

This review is read-only apart from this report. Nothing is committed.

Rulings cited as "UI brainstorm ruling 2026-10-05 HH:MMZ" are treated as decided and are
not re-litigated. Items marked *pending H0*, *pending Brian*, *likely*, *default* or
UNVERIFIED are known and are not counted. P-13 is held (placeholder only), and the open
O-n items stay open by ruling. Fold-table rows marked superseded are not counted.

## Counts

**0 Critical / 0 Important / 9 Minor / 8 Nit.**

### Findings that would change a rule's meaning, or touch ruled verbatim copy

- **R41-M6 (P-16's residual-writes sentence) and R41-N1 (P-16's "and nothing else").**
  Both sit in text the 06:36Z ruling adopted verbatim as the owner's copy. The fixes
  narrow wording only and change no rule, but they edit ruled verbatim text, so the
  owner decides.
- **R41-M8, reading only.** 08:30Z item 1 says "The online app accepts the session code
  only together with the matching closing code." The fix scopes this to a CHIPID still
  in progress (the atomic entry). That is a reading of the ruling, flagged for
  confirmation.
- **R41-N8 (RULE).** P-14's adopted example label ("Passphrase, 14 characters,
  hidden") tells any accessibility client a secret's length without the opt-in. Changing
  it would change the adopted text.

No other finding changes a rule.

### Defects in the addendum itself, for the framework thread

These are not counted. The plan's own Slint fold already flagged item 4 back.

1. **Stale precedence and status.**
   - The header's precedence line names "the UI spec, draft 21" and "the plan, draft 7".
   - §1 "Where the decision is recorded" still says UI §4.5, UI §14 item 1, gate G and
     plan §9 item 1 "still say 'pending'". All four are now folded.
2. **Stale "proposed" markers.** The 06:36Z ruling decided these, but F still marks them
   open:
   - G-4: "§10 P-17 offers one to the UI owner" (ruled "none");
   - G-5a: "Proposed, not decided (P-16)" and "The UI spec says nothing on logging or
     on the crash message";
   - §3: "Proposed, pending the UI owner (O-11, P-12)";
   - O-11's row: P-12 and P-14 are decided, and only P-13 is held;
   - §1 "Architectures": "UI D1 says only 'Linux, macOS and Windows'" (D1 now carries
     P-18).
3. **§3's accessibility row was not updated for P-14.**
   - The row still implements "left out of the accessibility tree unless opted in",
     with one variant that "exposes nothing".
   - P-14 is now adopted: by default a field is exposed by its role and a label, and its
     value comes only after the opt-in. P-14's own note says "The addendum follows the
     current text until the owner decides".
   - The row heading, the mechanism and the tree-walk test need the new default (role
     `text-input` and a hidden-value label).
4. **Jade.**
   - G-6a still defines an off-by-default `jade` cargo feature with a CI check.
   - G-16 still has "Jade's serial ids only if O-9 … enable Jade".
   - O-9 is still open, and G-6a's "Conflict flagged for the owners" paragraph says
     "UI §4.3 keeps Jade, and UI §14 item 3 is open".
   - P-13a is settled: Jade is simply absent from v1, so these passages are obsolete.
     The plan's P-13a row already flags this.
5. **§3's secret-screen list.**
   - It lists "Resume's View Secret (UI §4.6.2)" among the screens on the Sitting
     image.
   - View Secret is the Coldcard's own on-device screen (S §4.6.3 "Resume": "Coldcard's
     View Secret"). It is not a Refugium screen, so no Slint widget renders it.
   - S's "Where secrets are shown" rule names it because it is a moment when a secret
     is visible. It is not a screen of the app.
6. **P-1's adopted sentence reads as an accomplished fact.**
   - The sentence is "after the spike, with one Nix flake cross-building all three
     platforms". F §1 says "macOS was not attempted" (it needs Apple's SDK), and S §14
     item 1 keeps macOS builds open.
   - The sentence is ruled as proposed and is not re-litigated here. The framework
     thread may want to propose "designed to cross-build all three" for a later round.
7. **Diagnostics on Windows (UNVERIFIED; not fetched).**
   - G-5 builds `mr-gui` with `windows_subsystem = "windows"` (no console). G-5a sends
     diagnostics "to stderr only, and only with `--diagnostic`".
   - In general Windows behaviour, a GUI-subsystem process started from a console gets
     no console output unless it attaches to the parent console or the handles are
     redirected.
   - S §10.3 (owner's copy) says "Diagnostics go to the terminal only, on request", and
     points to `--diagnostic` on Linux only. F does not say how a Windows user reaches
     the diagnostics. It should state the mechanism (for example `AttachConsole`, or
     redirection only) or limit the promise to Linux and macOS.
8. **P-16's cross-references.** P-16's proposed text cites "§4.4 directs" and "(§4.6.2)"
   for rules that live elsewhere (R41-M5). The fix belongs in S, but F's P-16 carries
   the same text.

## External facts checked

Fetched this round from raw.githubusercontent.com and the crates.io API.

**Bitcoin Core** (`bitcoin/bitcoin`):
- **Cookie path.** At master, `src/rpc/request.cpp` `GetAuthCookieFile`:
  `GetPathArg("-rpccookiefile", COOKIEAUTH_FILE)`, then `AbsPathForConfigVal(gArgs,
  arg)`. In `src/common/args.cpp`, `AbsPathForConfigVal` joins a relative path to
  `GetDataDirNet()` (its `net_specific` parameter defaults to true in `args.h`). v28.0
  has the same code. This confirms S:329-330 ("Core resolves a relative
  `-rpccookiefile`, default `.cookie`, against [the network-specific data directory]").
- **Windows data directory.** `doc/release-notes/release-notes-28.0.md`: "The default
  data directory on Windows has been moved from
  `C:\Users\Username\AppData\Roaming\Bitcoin` to
  `C:\Users\Username\AppData\Local\Bitcoin`. Bitcoin Core will check the existence of
  the old directory first and continue to use that directory … (#27064)". This confirms
  S:330-333.
- **Chain names.** `src/util/chaintype.cpp` (master): "main", "test", "testnet4",
  "signet", "regtest". "testnet4" is absent at v27.0 and present at v28.0. This confirms
  S:334-335, and is relevant to R41-M4.
- **`signet_challenge`.** It is in `getblockchaininfo` (`src/rpc/blockchain.cpp`) at
  v29.0 (4 mentions), and absent at v28.0 and v28.1. This confirms S:335-337 ("Core 29.0
  and later report `signet_challenge` there").
- **Signet genesis.** `src/kernel/chainparams.cpp` `SigNetParams` builds the same
  genesis (`CreateGenesisBlock(1598918400, 52613770, 0x1e0377ae, …)`) for every
  challenge. So an older node's custom signet cannot be told apart by its genesis hash.
  This is relevant to the plan-side A1 note below.
- **No JSON-RPC over a local socket.** At master, `-rpcbind` takes `<addr>[:port]`
  only. `-ipcbind=unix…` is the separate IPC interface, not JSON-RPC. This confirms
  S:320 ("Core has no JSON-RPC over a local socket").

**Slint and winit:**
- crates.io: `slint` 1.18.1 exists (published 2026-09-21). Its features include `std`,
  `compat-1-2`, `accessibility`, `backend-winit`, `renderer-femtovg`,
  `renderer-software` and `unstable-winit-030` (F G-1).
- Slint tag v1.18.1, `api/rs/slint/lib.rs`: `pub mod winit_030`, with the note "This
  module is behind a feature flag and may be removed or changed in future minor
  releases".
- winit tag v0.30.13, `src/window.rs`: `pub fn set_content_protected(&self, protected:
  bool)`. On macOS it uses `NSWindowSharingNone`, which "doesn't completely prevent all
  apps from reading the window content, for instance, QuickTime". On x11 and Wayland it
  is unsupported. This confirms S §10.1's capture-exclusion bullet (S:2294-2296).
- docs.rs was refused by the proxy (403), so the raw sources were used instead.

**pico-sdk master, `otp_data.h`.** `CHIPID0` is 0x000, `LPOSC_CALIB` 0x011, `NUM_GPIOS`
0x018 and `INFO_CRC1` 0x037. `BOOT_FLAGS0_ROLLBACK_REQUIRED_BITS` is 0x800.
`DEFAULT_BOOT_VERSION0` is 0x04e and `DEFAULT_BOOT_VERSION1` 0x051. `PAGE63_LOCK1` is
0xfff. These match S:659-661, S:670-671, S:681 and S:740.

**BIPs** (`bitcoin/bips` master):
- BIP-85's path is `m/83696968'/39'/{language}'/{words}'/{index}'`, which matches S's
  "child <len>/<i>".
- BIP-39 gives 256 bits of entropy for 24 words, so S's "33 bytes for a 24-word seed,
  17 for 12" with the 0x00 prefix holds.

**Not re-fetched** (R40 verified them, and S has not changed in these places): TinyGo
v0.41.1's embedded block, pico-sdk `picobin.h`, the pico-bootrom-rp2350 A4 sources and
picotool 2.3.1 `main.cpp`.

**UNVERIFIED:**
- the RP2350 datasheet items S already defers to H0;
- the sealed fork image, which S marks UNVERIFIED and F9 proves;
- the Windows console behaviour of a GUI-subsystem binary (addendum item 7 above), not
  fetched.

## Critical

None.

## Important

None.

## Minor

**R41-M1. §10.1 replaced "Secret widgets" with "a secret field". The accessibility rule
for a secret display (words or an ms1 string shown, not typed) has gone, and the body
no longer says what a display exposes by default.**
- **Location**:
  - S:2303-2306: "By default a secret field is exposed without its value (its role and
    a label such as 'Passphrase, 14 characters, hidden'), so a screen-reader user can
    find it. Its value is exposed only after the user turns that on for the screen …";
  - S:1985-1986: "Secret widgets' values are the one exception (§10.1)";
  - the text replaced, at 6ea90f0 S:2209-2210: "Secret widgets are left out of the
    accessibility tree unless the user turns that on for the screen …";
  - F §3's secret-display row (`SecretText`, every `Text` with `accessible-role:
    none`);
  - P lane U's Done-when (P:2513-2514): "a secret widget shows its role and label but no
    value by default".
- **Problem**:
  - P-14 (adopted) is worded for a field. The old rule covered every secret widget,
    displays included: the hot child's words screen ("show my spending wallet's words")
    and "Load a seed from its plate", which shows a full cold seed.
  - S now states no default for a display. One builder may expose the shown words, a
    display's "value", to every accessibility client by default. Another may keep them
    out.
  - F (§3) and P (lane U) each fill the gap differently: "exposes nothing", or role and
    label.
- **Fix** (no rule change; it keeps the pre-P-14 rule for displays within P-14's
  pattern): add to S:2303-2306: "A secret display (words or an ms1 string shown) follows
  the same rule: its role and a label such as 'Word 3 of 24, hidden' by default, and the
  words only after the opt-in."

**R41-M2. A holder's closing report carries no revision id, but the closing check's
online rule compares the id. The holder's report "under the same rules" can therefore
be built with or without the id comparison.**
- **Location**:
  - S:427-429: the holder "reports their closing check's `KEY_INVALID` value and dump
    hash … with its closing code";
  - the guide order (S:461-462): "report the closing check's `KEY_INVALID` value, dump
    hash and closing code";
  - S:437-438: "The report is that entry's closing check, under the same rules as the
    creator's own";
  - step 6 (S:906-908): "types them into the online app beside the revision id";
  - S:1063-1064: "(at provisioning's closing check it compares the id and records the
    two values): any that differs is row C3";
  - P A9 holder gate (3) (P:1821-1824) lists the values and the code, with no id.
- **Problem**:
  - The creator's closing check types the id and compares it. The holder's report, as
    listed, has no id, so "the same rules" either adds an id line to the report (a third
    typed item) or skips the comparison for a holder.
  - The two builds differ in what the holder writes, what the creator types, and
    whether an id that changed between the holder's precheck entry and their closing
    check is caught (C3) before the plan is issued.
- **Fix**:
  - Say which. The closing check shows the id, so the simplest consistent wording is:
    the holder's report carries "the revision id the closing check showed, with its
    check characters, the `KEY_INVALID` value, the dump hash and the closing code",
    compared as at the creator's closing check.
  - Or write "a holder's report carries no id; the id compared is the precheck entry's"
    (*default*).
  - Plan A9 holder gate (3) and its test follow.

**R41-M3. On escalation from Retired to condemned, S and P disagree on whether the
exposure question is asked again.**
- **Location**:
  - S:561-564: "a condemning result on a Retired CHIPID … records it condemned, with
    that row's sub-id, condemned text and exposure";
  - S:1183-1186 (Retired paragraph);
  - P A9 (P:1634-1637): "its exposure by sub-id follows the window rules below …, the
    exposure question already asked at its retirement standing".
- **Problem**:
  - Take a CHIPID Retired with seeds (P7, P9 or C11), whose exposure question was asked
    at retirement, that later gets a (iii) row.
  - S's "that row's … exposure" asks the question again, over the same window, since no
    passing check has happened since.
  - P keeps the earlier answer.
  - The two builds differ in what the user is asked. They can also differ in the result
    if the user answers differently.
  - A Retired CHIPID with no seeds asks nothing either way. Sub-ids (i) and (ii) expose
    without a question either way.
- **Fix**: S adds P's clause: "an exposure question already answered for the same
  window at its retirement stands and is not asked again; (i) and (ii) expose by
  themselves". If the owner prefers re-asking, P changes instead. The point here is the
  disagreement.

**R41-M4. With testnet3 and testnet4 now kept apart (P-15), S never says which one a
"testnet" profile is.**
- **Location**:
  - S:311-313: "Create offers mainnet, signet and (Advanced) testnet and regtest";
  - S:317-318 (units: "testnet tBTC");
  - S:334-335: "The chain map keeps `test` (testnet3) and `testnet4` apart";
  - S:361-362 (Coldcard "Testnet4 on signet or testnet");
  - S:324-325 ("Core 26.0 or newer");
  - P A1 (P:1323-1325).
- **Problem**:
  - "Testnet" is one profile network, but Core reports two chains. A builder may map a
    testnet profile to `test`, to `testnet4`, or to either.
  - Only `testnet4` matches the Coldcard mode S names. `testnet4` needs Core 28.0 or
    later (verified: absent from `chaintype.cpp` at v27.0, present at v28.0), while S's
    node floor is 26.0.
  - The "wrong network for this profile" node state (S:347) cannot be built until this
    is decided.
- **Fix**: "testnet" means testnet4 (Core 28.0 or newer for such a profile; a node on
  `test` is "wrong network for this profile") (*default*). Or offer both as separate
  Advanced networks. Plan A1 names the mapping in its chain-map test.

**R41-M5. Two section pointers in P-16's next-start text point to the wrong places. A
Refugium crash also cannot interrupt an engraving.**
- **Location**: S:2392-2395: "in a sitting, follow the resume and wipe rules (§4.6.2),
  and treat a plate being engraved at the crash as §4.4 directs".
- **Problem**:
  - §4.4 contains no rule for a plate interrupted mid-engrave. The interrupted-engraving
    rules are §8 step 6's failure row ("the plate is spoiled …: destroy it and engrave it
    again"), §8.2 "Resume" ("treating an interrupted engraving as spoiled") and §4.6.3
    "Resume" ("A plate cut off mid-engrave is destroyed first").
  - The resume rules are §4.6.3 "Resume" and §4.6.5's "Resumable". The wipe rule is
    §4.4 "Overwriting is a delivered payload" and "Each cycle".
  - The SeedHammer engraves on its own PD supply, disconnected from both computers (§4.4
    "Each cycle"; §4.6.3 item 7). So a Refugium crash interrupts a payload write, never
    an engraving. What the next start can know about is an engraving the online app
    still shows as not "engraving completed" (step 6).
  - Read literally, "§4.4 directs" sends the implementer to a section with nothing to
    implement.
- **Fix** (pointer change, no change to the copy's meaning): "follow the resume rules
  (§4.6.3, §4.6.5) and the wipe rule (§4.4), and treat a plate that step 6 does not
  show as engraving completed as §8 step 6 and §8.2 direct". F's P-16 carries the same
  pointers (addendum item 8).

**R41-M6 (verbatim copy). §10.3's "A sitting writes nothing outside the sitting drive,
tmpfs included" contradicts the sitting writes S requires elsewhere.**
- **Location**:
  - S:2404-2405 (P-16, verbatim);
  - S:1638-1639: used plan sticks "are wiped on the offline computer after the closing
    sitting";
  - §4.4 "USB channel" and "Overwriting is a delivered payload" (S:1205-1210,
    S:1240-1245): the sitting writes payloads and wipe payloads into the SeedHammer's
    flash;
  - §8.2 "Abandon" (S:2255-2256): the sitting drive's files are "wiped in a sitting".
- **Problem**:
  - Read as written, a plan-stick wipe or a payload write breaks the sentence, and an
    implementer or a no-write test author (S2, G-4) could take it as forbidding them.
  - In context the sentence means "no residual file", but the only qualifier is the
    bullet's title.
- **Fix** (wording; edits ruled verbatim copy, so the owner decides): "A sitting writes
  no file outside the sitting drive, tmpfs included; the writes its steps name (payloads
  and wipe payloads to the SeedHammer, a plan stick's wipe) are not residual writes."

**R41-M7. A precheck entry for a condemned CHIPID is refused with a reason that is false
for that board. The no-downgrade pointer also sends a condemned CHIPID to an image
check.**
- **Location**:
  - S:564-571: "A precheck entry (row P1) typed for a CHIPID held as provisioned or
    condemned is refused too, … since that would be a downgrade: an honestly
    provisioned board cannot pass the precheck again …, so the board is not the one
    Refugium holds under that CHIPID, or the CHIPID was mistyped, and the online app
    points the user to the guide";
  - S:551-556: an unprovisioned or refused record for a CHIPID "recorded as in progress,
    provisioned or retired" is rejected and "points the user to an image check";
  - P A9 (P:1630-1631): "on a CHIPID recorded condemned, A9 rejects any record but a
    further condemned outcome".
- **Problem**:
  - A board condemned at its own precheck (P4, P6), or by C3 while in progress (a
    re-typed precheck entry with a differing id, S:619-621), can be exactly the board
    Refugium holds under that CHIPID. Some of those can pass a later precheck as a
    prefix.
  - Telling the user "the board is not the one Refugium holds … or the CHIPID was
    mistyped" is untrue for such a board, and it invites them to retype or retry a
    condemned engraver.
  - The rationale ("an honestly provisioned board cannot pass the precheck again")
    covers only the provisioned case.
  - The no-downgrade sentence does not list condemned, so a reader cannot tell whether a
    refused record on a condemned CHIPID gets the image-check pointer. An image check
    cannot lift condemned, the same dead end R40-M5 fixed for Retired.
- **Fix** (no rule change; refusal unchanged, text only):
  - "For a CHIPID held as condemned, the online app shows the Condemned text instead
    (condemned is terminal)."
  - In the no-downgrade sentence: "…, or, for a Retired or condemned CHIPID, shows the
    Retired or Condemned text for it, since no image check lifts either".
  - P A9 follows.

**R41-M8 (reading of 08:30Z item 1). Once a CHIPID whose closing check opened a session
is provisioned, S does not say whether that session's code can still be accepted, or
whether closing values can be accepted without it.**
- **Location**:
  - S:938-940: "The online app accepts that session's code only together with the
    matching closing code and the closing values";
  - S:607-609 (the closing values accepted "only with a closing code that matches");
  - S:1035-1043 (the lost-code texts: the closing-check text only "while the CHIPID is
    still in progress"; otherwise "Run an image check … type session N; it shows that
    session's code");
  - P A9 (P:1713-1714, and the test at P:1909-1911: "its code alone is refused").
- **Problem**:
  - Suppose the user types the closing values and a matching closing code, with the
    session code mistyped or left out.
  - **Build A** accepts the closing values, since they meet the registry rule, and the
    CHIPID becomes provisioned. Then:
    - the session's code is never "together with" a closing code again;
    - the in-progress lost-code path is no longer offered;
    - the ordinary image check's code for session N is refused as "alone";
    - a closing check run again would be C3 (closing values for a CHIPID not in
      progress, S:609-612), and so condemns.
    - Mint then waits for a code that can never be accepted, and the user may follow the
      text into a C3.
  - **Build B** treats the three as one entry and refuses all of them.
  - The session code is the ordinary one, so after provisioning the app cannot tell
    session N's code from any later check's anyway.
- **Fix**:
  - "While the CHIPID is in progress, the closing values, the closing code and, when the
    closing check opened a session, that session's code are one entry, accepted or
    refused together (refused, they are typed again). Once the CHIPID is provisioned,
    that session's code is accepted from an ordinary image check of session N like any
    session's."
  - Owner to confirm this reading of 08:30Z item 1's "only together". P A9 adds the
    tests.

**R41-M9. The exposure question's fill-in makes "since" carry the session that took the
seeds. "Since session N" reads as excluding session N.**
- **Location**:
  - S:1112-1122: "During any session since <the last passing check>, did the
    SeedHammer leave your sight …", filled in "by session number and date, or
    'provisioning, <date>' …, or, with no passing check and a session issued, 'session
    N, issued <date>'";
  - P A9 (P:1768-1771).
- **Problem**:
  - With "session N, issued <date>" (08:15Z item 3, 08:55Z item 2), session N is the
    first session that took seeds, and it must be inside the window. The same holds for
    the session a passing check opened.
  - "During any session since session 4, issued 12 Oct" invites the user to answer only
    for later sessions. They may answer "No" while the SeedHammer left their sight
    during session 4 itself, and so expose no seeds wrongly.
  - "Yes" and "I don't know" expose everything from that point, so only "No" is at
    risk. That is exactly the answer the question must get right.
- **Fix** (wording only; window unchanged): "During session N or any later session
  (session N, issued <date>), did …", and "During any session since provisioning
  (<date>) …" for the provisioning fill-in. P A9's text test follows.

## Nit

**R41-N1 (verbatim copy).**
- **Location**: S:2384-2391: "A crash shows: 'Refugium stopped unexpectedly.' with the
  version and the source location, and nothing else: …. On Linux and Windows, a crash
  within a few seconds of the first frame … adds: 'Try starting it with
  --software-render.'"
- **Problem**: "And nothing else" is contradicted two sentences later by the hint the
  crash text adds. The ruled point is "never says what did or did not happen", which the
  hint respects.
- **Fix** (owner's copy): "… the version and the source location, and nothing about
  what did or did not happen".

**R41-N2.**
- **Location**: S:1070-1080: "Sub-id (i) counts from provisioning, which as a window's
  start means the CHIPID's P1 (precheck) entry …"; then "For a CHIPID with a session
  number issued and no passing check …, every window, (i)'s included, starts at the
  issue of the first session number issued for it".
- **Problem**:
  - For a CHIPID in progress with a session, the two sentences give (i) two different
    starts: the P1 entry and the first issue.
  - No seed exists before the first issue, so the exposed set is the same. The literal
    texts still disagree, and so do any dates the app shows.
- **Fix**: "… every window but (i)'s starts at …; (i)'s start, the P1 entry, precedes
  it and exposes the same seeds".

**R41-N3. Row C3's lost-sheet reason.**
- **Location**: C3's user text (S:1154): "for a CHIPID Refugium holds as provisioned,
  the reason given is that a lost sheet can't be checked against the board (a closing
  check compares nothing with what the board held at provisioning), and for a CHIPID
  with no entry, that a lost sheet cannot be told from a board provisioned elsewhere".
- **Problem**:
  - "A lost sheet can't be checked against the board" is garbled: the sheet is lost, and
    it is the board that cannot be checked.
  - The cell also gives no reason for closing values typed for an unprovisioned,
    Retired or condemned CHIPID, which are C3 too (S:609-612).
- **Fix** (wording only, under 08:55Z item 3):
  - "Without its check sheet, this board can't be checked against what it held at
    provisioning: a closing check compares nothing, so it would accept any change made
    since."
  - For every state other than provisioned or no entry: "Refugium shows no provisioning
    in progress for this SeedHammer."

**R41-N4. Citations of 08:55Z and 08:35Z.**
- **08:55Z item 4 is not cited.**
  - The holder writing the CHIPID and revision id by hand on blank lines is 08:55Z item
    4. S folds it only as "PLAN-R27-M4 option (a); R40-M2's printed-lines fix is not
    taken" (§15 R40-M2 row, S:3221).
  - The header (S:179-181) and the R40 table intro (S:3209-3212) say 08:55Z "confirms
    three readings". P A11 cites "08:55Z, item 4".
- **08:35Z holder-flow item 1 is cited for "printed".** S cites it at S:419-421 and
  S:1584-1585, but its verbatim text is only "The holder's number goes on the holder's
  own check sheet".
- **Fix**: cite 08:55Z item 4 in the holder bullet, in §4.6.2 "The paper" and in the
  header, and say "four" in the R40 intro. Cite "printed" as the fold's (R40-M2/P A11)
  rather than 08:35Z's.

**R41-N5.**
- **Location**:
  - S:430-433: "the holder writes the CHIPID and revision id on it by hand from their
    Sitting's screen at the precheck they run with the sheet in hand";
  - against S:458-459 ("run the precheck again if the Sitting was stopped") and row
    P1's cell;
  - P S4 "Codes and records" (P:2263-2265): "from the read-only precheck run again
    before the number is typed", unconditionally.
- **Problem**: One sentence implies a second precheck every time, one makes it
  conditional, and P makes it unconditional. Whether the Sitting must re-run the
  precheck before asking for a holder's number can therefore be built two ways.
- **Fix**: "from their Sitting's precheck screen (run again if the Sitting was
  stopped)", and align P.

**R41-N6.**
- **Location**: S:2405-2409, P-16's helper note copied verbatim: "Note for the owner
  [R5-N3]: …", and "G-4's no-write test covers the helpers".
- **Problem**:
  - Inside the owner's own spec, "Note for the owner" reads as an instruction addressed
    to the reader.
  - "G-4" is an addendum id with no "addendum" qualifier. The same bullet does say "the
    addendum's G-17".
- **Fix**: drop "Note for the owner", and write "the addendum's G-4 no-write test".

**R41-N7.**
- **Location**: D3 (S:236): "Packaging is the framework thread's (*pending*: …)".
- **Problem**:
  - The ruling keeps O-6 (D3 packaging, owner Brian) open, cited to the addendum.
  - D1 cites O-8, but D3 cites no O-n, and "the framework thread's" reads as if the
    thread decides.
  - §15's open-items row says O-8 is cited at D1 and says nothing of D3.
- **Fix**: "Packaging is Brian's (*pending*, framework addendum O-6); the framework
  thread recommends tarball + AppImage, …".

**R41-N8 (RULE).**
- **Location**: S:2303-2305: the default label "Passphrase, 14 characters, hidden"
  (P-14, adopted text).
- **Problem**:
  - Without the opt-in, any accessibility client on the machine can read every secret's
    length: the profile passphrase, the RPC password, and a BIP-39 passphrase typed in a
    sitting.
  - The opt-in's own warning ("other programs can read it") is about the value only. A
    length cuts a brute-force search, and nothing else on the screen requires it.
- **Fix** (would change adopted text, so it is the owner's): "a label such as
  'Passphrase, hidden'", with the length exposed only after the opt-in.

## Plan-side differences (for the plan thread, not counted)

- **"With the guide or kit".** The plan still sends the holder's number "with the
  holder's guide or kit": A9 holder gate (2) (P:1811-1812), its test (P:1924-1925), S4
  "Codes and records" (P:2270), A11 (P:1999-2000), A10 (P:1980), P:1449 and the header
  (P:63).
  - S (R40-M1, *default*) has the guide reaching the holder before their precheck, and
    the check sheet carrying the number following once the creator has typed the entry.
  - A9 gate (2) states both in one sentence (P:1811-1816).
- **A1, custom signets on older nodes.** S:336-337 leaves to A1 how an older node's
  custom signet is told apart. A1 (P:1325, P:1339-1340) gives no mechanism, but its
  tests run on Core 26.0, which has no `signet_challenge`.
  - Every signet shares one genesis block (verified, `chainparams.cpp`), so the genesis
    hash cannot tell them apart.
  - A1 should name a mechanism (for example the block at height 1, or the network magic
    if exposed) or refuse custom signets below 29.0.
- **A9's escalation exposure (R41-M3)**, the **holder report's id (R41-M2)**, the
  **one-button acceptance (R41-M8)** and the **condemned P1-entry text (R41-M7)** need
  A9 wording and tests once S decides.
- **S4 outcome table, P7 Exposure cell (P:2311).** It omits "counted from the first
  session number's issue", which A9 carries. Not a contradiction.

## Judgements (the brief's checklist)

| Item | Verdict |
|---|---|
| P-n folds against the 06:36Z ruling | **P-1** (§4.5): verbatim (checked by script), and cites PR 3's head commit and merge, both verified in git. **P-2** (§14 item 1): verbatim. **P-12** (§10.1): the passphrase and RPC password use the widget, "not secrets in the sense above"; the § pointer was corrected from §4.6.1 to §4.2 and §10.3, which is acceptable. **P-13**: held, placeholder row citing O-11 and P-13, with no body text. **P-13a**: Jade simply absent (§4.3, §13, §14 items 3 and 12); no feature text folded. **P-14**: the optional text adopted in §10.1 and §5.5; displays left uncovered (R41-M1); the length label is flagged (R41-N8). **P-15** (§4.2): folded, with facts verified; the "testnet" profile is undefined (R41-M4). **P-16**: both bullets and the helper note verbatim (checked by script); the "never says what did or did not happen" rule is kept; the P-21 dependency is cited; pointer defects (R41-M5), a literal contradiction (R41-M6) and "nothing else" (R41-N1). **P-17**: none, no text. **P-18**: D1, *pending* Brian, O-8. **Plan-side P-n**: listed only. |
| §4.4 table P1 to P9 and C1 to C12 against P S4, row by row | **Match** in condition, outcome, sub-id and exposure for every row. S's P1 Outcome carries R40-M4's held-CHIPID refusal, which P keeps in A9, not in S4's P1 cell. P's P7 Exposure cell omits "first session number's issue", which A9 has. P's C3 Outcome words the lost-sheet reason by PLAN-R27-M10, and S by 08:55Z item 3. None of these contradicts. |
| Severity and evaluation order | S (S:1086-1099) and P S4 Order (P:2177-2199) agree. |
| Registry states and transitions | Unprovisioned, in progress, provisioned, Retired (P7, P9, C11) and condemned. Terminal: condemned; Retired, with escalation to condemned only (08:55Z item 1), consistent in S and P. **Gaps**: the exposure question on escalation (R41-M3); the condemned P1 entry's text and the no-downgrade pointer (R41-M7). |
| Provisioning number | Asked after the read-only precheck and before the first write, for holders and creators alike (S:600-605, S:855-858; P S4 Order and Codes). It is the same on re-entry and carries check characters; a differing re-typed id is C3; the state is tested first. Consistent. |
| Closing code and two codes | The closing code is over the number and the CHIPID; the session code is unchanged; two codes once in a board's life; a holder's closing code has no session. A failed closing check shows no closing values (PLAN-R27-M1). The "no number" mark is its own input (PLAN-R27-M2). **Gap**: acceptance once provisioned, or when closing values come without the session code (R41-M8). |
| Holder flow | The order is consistent with 08:15Z and 08:35Z: entry first, number on the holder's own check sheet, closing report with closing code, plan after it. The sheet carries the printed number with blank lines for the CHIPID, id and closing values (08:55Z item 4). **Gaps**: the id in the holder's report (R41-M2); the re-run wording (R41-N5); citations (R41-N4). P's "with the guide or kit" is plan-side. |
| Exposure windows | (i) from provisioning (the P1 entry); the others from the last passing check; with no passing check and a session issued, from the first session number's issue, in S's registry, step 6, the rules, the fill-in, Retired, and the P7, P9 and C11 cells; a holder's from plan issue. **Gaps**: the (i) wording (R41-N2); "since" in the question (R41-M9). |
| User texts against rows | P1 to P9, C1 to C12, Condemned, Retired and the lost-code texts match their rows. **Open**: R41-M7, R41-M9, R41-N3. |
| Typed-return counts | Four in §4.6.2 (S:1615-1625) and four in §10.1 (S:2318-2327). The number, the closing code and the one-button session code are said to add no return. P-12's fields are inputs, not returns. Consistent. |
| Cross-references | Every §n in S resolves. The unresolved ids by script are §0, §1a, §3a, §3b, §5c and §7a, all plan or mr1 sections and so named. Quoted subsection names resolve. **Wrong**: §10.3's "§4.4 directs" and "(§4.6.2)" (R41-M5). FOLLOWUPS commit 1ed0eae and PR 3 (12d81b1, a8dd5f2) verified. |
| §15 tables against the body | The R40 table and the Slint table describe the body. The R40 intro omits 08:55Z item 4 (R41-N4). The superseded rows are marked. |
