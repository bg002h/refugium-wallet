r1: 0C/4I/5M/0N

# Walk-2 PR 3 spec review r1 (refugium-wallet PR #54, head 53a4a84)

- Reviewer: Opus, medium effort, independent of the author. Brief: coordinator
  `briefs/walk2-pr3-spec-r1.md` with `briefs/review-brief-template.md`.
- Artifact: `design/SPEC_ui_refugium_wallet.md` and `design/FOLLOWUPS.md`, `af08994..53a4a84`
  (spec commit 23558f0; author report `design/agent-reports/walk2-pr3-spec-author.md`).
  `design/SPEC_framework_slint.md` is not touched by PR 3.
- Every finding is [fold] of 23558f0 (spec author: Opus per RULES; the author report does not
  record its effort).

## What I ran

- `python3 scripts/spec-walk2-pr3-check.py` once (mr `0.1.0-dev (922027fe)` on PATH): exit 0,
  107 `ok`, 0 `FAIL`.
- The example's Mint (`owner-heir`, sealed), the executor-mode Mint, the `classic` Mint, the
  `owner-heir-tr` and `2of3-heir-tr` role tables, the step 3 path call for all four base
  presets, and three row-1 refusals (one record on two seats both ways, one off-path record).
  The path call prints `--keys` and no other legend flag; set id `c28a084c0fcb06a1` and
  digest `7cd98b1f15bf0b1b` as quoted; stored numbering equals typed numbering on every run;
  the executor kit reads `ms1 plates: none` / `mk1 plates: seats @0, @1` and the heir's
  `card: none (… executor helper1)`, total 7.
- Printed command: `mr verify MR1_CARD --network signet --digest 7cd98b1f15bf0b1b` → exit 1 with
  the placeholder refusal quoted in the new journey row. `mr current --help` (`--lead`: "2y,
  26w, 30d, 36h") and `mr verify --help` (`--seat-lines`) match the legend lines.
- Read at mr 922027fe: `TEMPLATE_PRESETS` (descriptions, "about 410 days"),
  `PRESET_PRIVACY` / `preset_notes` (private, as the spec says), the off-path assembly in
  `app/create.rs` L1000-1270 (row 1: clauses `seat @<i>: … is at …, not at this seat's path …`
  joined by "; ", hints "same key as typed @j's", coin-type and round hints; an all-coin-type
  line begins `every key is at …` and so matches no row, falling back to the generic reason),
  `kitrun.rs` L265-367 (kit header, `ms1`/`mk1` forms, bag, `card: none`), `tip::fmt_int`,
  `guard::set_end_warning`, `seeds::block_table`.
- Read at af08994: `refugium-view/src/create/keys.rs` (what a key field accepts),
  `create/mod.rs` `take_result`, `create/run.rs` `Called`, `ui/round/create.slint` Step 4/5.

## Important

### I-1 [fold] "What Mint makes": the Key record column is undecided for most field texts

Location: §8.3 "The summary before Mint", item 2 (and item 5's Copy text, which repeats the
column).

The column has three cases: "an accepted key record" (show the text between `[` and the first
`/`), "an accepted mk1 plate" ("mk1 plate"), otherwise "not yet". Nothing defines "accepted"
or how a record is told from a plate. At af08994 a key field gives a record
(`KeyField::record()` is `Some`) for ANY non-empty text the seed rule, the `@<k>=` label rule
and the SLIP-132 check do not refuse (`crates/refugium-view/src/create/keys.rs`, `normalise`):
a bare `tpub…`, `[9a6a2580]tpub…` (no `/`), an mk1 plate in groups, or a typo all pass. For
`[9a6a2580]tpub…` the rule "between its `[` and its first `/`" runs past `]` into the xpub (or
finds no `/` at all); for a bare xpub there is no `[`; for an mk1 plate the implementer must
invent a test. The column can thus print a wrong "fingerprint" or nothing decided, on the one
card whose job is to say what Mint will make.

Fix text (replace item 2's fourth cell rule):
"…; and, from the seat's key field (`KeyField::record()`, the text after its `@<j>=`): when
the field gives no record, "not yet"; when the record begins `[` and the text from after the
`[` up to, not including, the first `/` or `]` is 8 hexadecimal digits, those 8 digits in
lower case (value role, Plex Mono 14 px); when it begins `mk1` in any case, "mk1 plate";
otherwise "entered (mr reads it at Mint)" (hint role). mr checks every record at Mint; this
column reads only the text."
and in item 5, "key record <the fourth column's text>" stays as is.

### I-2 [fold] Minted's block and dates: which Mint's tip is undecided after a refused re-Mint

Location: §8.3 "What step 4 shows from the `Outcome`", Minted items 1 and 3; the re-Mint
bullet ("keeps the earlier card: its 'Set id', 'Card digest', 'Card', panel, step 5 and 'Save
as text file…' stay as they were").

Item 1's "<h> the Mint request's `height`" and item 3's `<D>` "from the Mint request's
`height` and `time`" do not say which request. A refused re-Mint is a later request at a later
tip (each Mint job reads its own tip, §4.2.1 R14), and the re-Mint bullet's list of what stays
does not include the headline or "Who can spend". `run::Called` (af08994) carries no tip, so
the implementer must add one and choose: an implementer who keeps "the last request's tip"
shows "Set c28a…, minted at block <later h>" while the kept card's kit notes say `--height
324700 --time 1790985704` (the re-mint tip a holder must use). That is a wrong block on the
Minted summary, the brief's first hunt.

Fix text: in item 1, "<h> the `height` of the Mint request that gave the shown card, kept with
the card (a later Mint that mr refuses changes neither it nor `<D>` in item 3)"; in item 3,
"`Dating::Live(Tip { height, time })` from that same request"; and add to the re-Mint
bullet's list "the headline and set line, 'Who can spend, and when', the to-do list, 'Keep a
copy' and 'Saved to'".

### I-3 [fold] Step 4's order before Minted is undecided, and row 4's lead points "below" at a tick shown above

Location: §8.3 "The summary before Mint", "First-word checks", "What step 4 shows", code 1 and
the P-14 table row 4.

PR 3 fixes step 4's order for the Minted state ("After the Minted section come the first-word
checks, the consents and 'This Mint was refused'") but not for a first Mint's code 1 or 2:
the text places "What Mint makes" after the intro and the first-word checks after it, and says
nothing of where the consents, the job line and the refusal (lead, failure lines, reason,
"Show details") stand. At af08994 `Step4` puts the consents ABOVE the refusal block
(`ui/round/create.slint` Step4: `FirstWordChecks`, node opener, working line, job text,
consents, Guided consent, then `has-shown`). Row 4's lead says "in Advanced, tick
`--same-seed` below to accept it": with the built order, and with the stated Minted order, the
tick is above the lead. Following the advice literally, the holder looks under the refusal and
finds nothing.

Fix text: add after "The summary before Mint"'s last paragraph: "Before Minted, step 4 shows,
in order: the intro, 'What Mint makes', the first-word checks, the node line, the working line
and the job line (as today), the consents and the Guided consent text, then a Mint's code 1 or
2 result (its lead, failure lines, reason line and 'Show details')." In row 4's lead replace
"tick `--same-seed` below" with "tick `--same-seed` above".

### I-4 [fold] "This Mint was refused": whether the reason line shows is contradicted

Location: §8.3 code 1 ("then the code-1 reason line …"), the re-Mint bullet ("its lead
[D24-E26] and failure lines first, then its own 'Show details'"), and Build impact item 5
(and FOLLOWUPS `walk2-pr3-build-impact` 5: "'Correct it at step <n>, then press Mint again.',
on a first Mint and on a re-Mint").

The re-Mint bullet lists lead, failure lines and "Show details" and no reason line; Build
impact 5 says the reason line shows on a re-Mint too. The implementer must pick one.

Fix text: in the re-Mint bullet, "(its lead [D24-E26], failure lines and code-1 reason line
first, then its own 'Show details' with that `Outcome`'s panel, §4.1.1)".

## Minor

- M-1 [fold] "Who can spend, and when" on a `classic` card says the heir spends "from block
  1,260,000" while mr's text says slots 15 and 16 open the heir's path at the tip (`slot 15:
  the @1 path opens at height 324,700`); true for slot 0, where Refugium receives. Conditions:
  Advanced with slot table `classic`, and a deposit to slot 15/16 made outside Refugium with
  `--open-slot`. Fix: add "(slot 0, where this version receives)" to the heading's line.
- M-2 [fold] The placeholder legend's closing claim "These are the capitalised placeholders of
  mr 922027fe's Minted text" omits the one-letter ones (`@I=sc:X`, `record K → seat @I`,
  `--accept-12-word N`; the check script lists `X`, `I` as non-placeholders); mr's text
  explains X and N in place.
- M-3 [fold] Step 5's kit notes hold the same placeholders and flags (MR1_CARD, THEIR_SEEDS,
  `--seat-check`) but step 5 shows neither the placeholder legend nor legend lines; they are one
  step back under step 4's "Show details".
- M-4 [fold] Step 5's per-kit "Show this kit's notes" keeps "its own state for the session",
  but which kit's state a card takes after a re-Mint that changes the kits is unsaid; say "by
  the kit's token".
- M-5 [fold] "Keep a copy" says the file holds "no seed, no passphrase"; it does hold every
  seat-check value and fingerprint, which with a seed test a passphrase (mr's own notes say so).
  Secret-handling class: never C or I.

## Deferred minors in touched text (re-graded)

- `walk2-pr2-spec-r1-deferred-minors` M-6 (glance "Copy" puts names on the clipboard): PR 3's
  "What Mint makes" Copy does the same; still Minor (privacy class).
- `walk2-pr2-spec-r1-deferred-minors` N-1 ("the width they are given"): repeated for step 5's
  kit cards; still a Nit.
- `walk2-pr2-plan-r1-deferred-minors` M-1 (Path line block vs path-alone block): its sentence
  was rewritten in step 3 with the same content; still Minor.
- None is now C or I. M-2 of `walk2-pr2-spec-r1` is closed by D24-E20 as the author says
  (checked: the sentence's numbers, 65,535 × 9 min = 409.6 days, are right).

## Checked and clean (no finding)

- P-14 rows 1 to 5 against mr's lines: each row's pattern matches only its own refusal; row 1's
  "every clause that begins `seat @<i>: `" names exactly the off-path seats (the "same key as
  typed @j's" and `see …` clauses do not begin so); stored = typed numbering on every preset
  and `-tr` form run.
- "Keep a copy" holds no seed and no names: Create sends tokens only, no request carries a
  seed, and `secret_lines` is empty with no `--seeds`.
- Legend lines: the path call names `--keys` only; Minted names `--keys`, `--seat-check`,
  `--digest`, `--set-id`, `--seeds`; the Create lines name fields that exist.
- Kit reading, tiles, counts and "Plates to engrave" on the sealed, open, executor, taproot,
  `classic` and two `2of3-heir` mints (script and my executor run).
- Icon paths (`WizIcons.check`, `WizIcons.circle`), `tip::fmt_int`, `format::when` and
  `wait_text` exist where cited.

## Design concern (ungraded)

- Row 4's reason line "Correct it at step 2, then press Mint again." sits beside a lead whose
  other remedy is a consent tick that itself runs the Mint; Brian may prefer the reason to name
  both.
