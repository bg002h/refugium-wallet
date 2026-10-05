# PLAN-R23: full review of plan draft 8 at 261d588 (R22, R35, 06:45Z and 06:55Z folds)

Scope: the whole of `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` (P) at 261d588, branch
`claude/project-thread-rcj081`. I checked it against:
- the UI spec at the same commit (S), §4.4 in particular;
- `PLAN-R22.md` and `UI-R35-review.md`;
- the rulings 06:30Z, 06:45Z (with its point-3 clarification) and 06:55Z, and
  `RULINGS-0440Z-0455Z-verbatim.md`;
- `git diff 15a4b54 261d588`;
- `design/agent-reports/PLAN-R15-revid-vectors.py`.

The review was read-only, apart from this report.

## What I verified

- **Vectors.** I ran `python3 -B design/agent-reports/PLAN-R15-revid-vectors.py`.
  - Every id and status in P §3b matches the script: V1 to V13 and V18 to V22, including
    V22, which is refused with no id.
  - V1's preimage (866 bytes) and V3's (967 bytes) are byte-identical to the script's
    output. Their SHA-256 prefixes are 0833bcf14fbd482b and 64e8fb37bd09e010.
  - The script's diff since 15a4b54 adds only `RETAIL_LOCK` (empty, so every lock row
    defaults to 0), the lock split of 06:55Z item C, and V22. Precedence is right: an
    unreadable row outside the walk under a retail lock returns `unreadable` (P6)
    before any refusal (P7).
- **Page-lock addressing**, checked against pico-sdk `otp_data.h`:
  - `PAGE0_LOCK0` is 0xf80, `PAGE0_LOCK1` 0xf81, `PAGE1_LOCK0` 0xf82 and
    `PAGE62_LOCK0` 0xffc.
  - `LOCK_BL` is bits 5:4 of LOCK1, with values 0 to 3 for read-write, read-only,
    reserved and inaccessible.
  - So §3b's "page r/64, locks at 0xf80 + 2·page and the next" is correct. It follows
    that the page 1 and page 2 lock rows (0xf82 to 0xf85) sit on page 62, whose locks
    (0xffc and 0xffd) are revision bits (see R23-M2).
- **§3b fixed and revision bits.**
  - The fixed list is slots 1 to 3, `KEY_VALID`, `KEY_INVALID`, `DISABLE_OTP_BOOT`, the
    `ENABLE_OTP_BOOT` clear rule, `SECURE_BOOT_ENABLE` (named, with 06:45Z item 1
    cited), and the locks of pages 1 and 2 (06:45Z item 2).
  - Everything else is a revision bit, slot 0 and the other pages' locks included.
  - This agrees with the table, with the script's `MASK`, `RAW` and `NOREV`, and with
    S §4.4 "Expected OTP state".
- **§6.**
  - The table has 60 phases, and every dependency it names is a phase or an external
    gate.
  - A DFS finds no cycle, and every phase is upstream of R4.
  - The body Depends lines of H0, the M lane, the E lane, the A lane, S1 to S7b and U0
    agree with their §6 rows.
- **Table integrity.**
  - Between 15a4b54 and 261d588 the only table rows that changed are: §0's spec row and
    its new rulings-log row; the `SECURE_BOOT_ENABLE` row and the pages 1 and 2 lock row
    in §3b; the 20 rows of S4's outcome table; and the new §10 R22 table.
  - Every other table, every earlier fold table included, is byte-identical.
  - Every table has a constant column count.
- **Fold coverage.** §10's R22 table has a row for every R22 finding (I1, I2, M1 to M9,
  N1 to N6) and every plan-side R35 item. It also covers 06:45Z items 1 to 7 (item 3
  with its clarification) and 06:55Z items A to F. I checked each fold in the body, and
  each is carried, except for the items below.
- **S4 against the spec's §4.4 table.** The row ids, checks, outcomes, sub-ids and
  exposure agree, except for the differences listed in R23-M2, R23-M3, R23-M4 and
  R23-N4. Every condition is covered once, apart from the overlaps noted.
- **External facts.** I checked the `otp_data.h` lock and row addresses above. Nothing
  else changed in this round that needs an external source.

## Critical

None.

## Important

**R23-I1. Row P2's "every bit of provisioning's writes is set" does not say how the
optional `KEY_INVALID` step counts. One literal reading sends a default
(non-Advanced) provisioned, seeded board through the precheck, where P1 erases its flash
before any image check (P:1414-1418, P:1486, P:1407-1411; S:514-517, S:685).**

- Provisioning's writes include "Advanced `KEY_INVALID` (only if chosen)". Advanced is
  off by default, and nothing on the board records whether it was chosen.
- Reading 1: "provisioning's writes" includes `KEY_INVALID`. A default provisioned
  board then fails P2 and goes to the precheck. Its state has `DISABLE_OTP_BOOT` and the
  page locks set but `KEY_INVALID` clear, and that state fits the fixed order with the
  optional step skipped. It is therefore an accepted "prefix", and P1 runs: "repeats
  steps 2 and 4". Step 2 erases the explicit range on a board that has taken seeds, and
  only then does the image check run.
  - This erases exactly the evidence C6 (an unknown image, sub-id (ii), exposure
    without a question) and C7 exist to find.
  - It is the case 06:30Z item 2 closed ("a fully provisioned board ... goes straight
    to the image check").
  - A9's no-downgrade rule does not catch it, because the record that results is
    "provisioned".
- Reading 2: the locks set with `KEY_INVALID` clear is out of order. The board is then
  condemned (iii) by P6, an honest seeded board condemned.
- Only reading 3, "every mandatory write set, and `KEY_INVALID` either way", gives the
  intended routing. The page-lock step, if the spec change of 06:45Z item 2 turns out
  to be a no-op, has the same question.
- P2's test covers only "a complete sequence" and a slot-2 key. It has no default
  (non-Advanced) board.

Fix:
- Define the complete sequence in S4's Order paragraph and in row P2 as every bit of
  every mandatory write set: slot 1's key rows and valid bit, `DISABLE_OTP_BOOT` in its
  three copies, and the page locks of pages 1 and 2. `KEY_INVALID` may be clear or 0xC.
- State that the precheck never treats a complete sequence as a prefix.
- Add P2 tests for a non-Advanced and an Advanced complete board, each sent to the
  image check with its flash untouched.
- Mirror this in S step 1 and in row P2.

## Minor

**R23-M1. The "retail value" of a lock on a page provisioning never writes is
ill-defined across revisions, and does not ship (P:357-363; script `RETAIL_LOCK`; S3
P:1342-1375; erratum 12 P:204-210).**

- The lock rows of pages 0 and 3 to 63 are revision bits, so they can differ between
  recorded revisions.
- §3b says "the retail value of a lock is H0's read of it on the retail units recorded
  so far". If two recorded revisions have different page-0 locks, a board matching
  either can be P6 or P7 depending on which one is "the" retail value.
- "Recorded so far" changes over time, so the same board can move between P6 and P7
  across releases.
- At the precheck the value must come from the signed release. Neither S3's contents nor
  erratum 12 lists it, and it is not obviously derivable, since the row in question
  leaves no id to key on.

On the interpretive point, the worker's reading is sound: the retail value is H0's
recorded retail read, and the vectors take 0. It needs this definition, though.

Fix:
- "A lock holds its retail value when it equals that lock row's value in some revision
  recorded in the running release's reference data (S3)." The alternative is "in every
  recorded revision", which condemns less often; name whichever is chosen.
- Say that S3's signed reference data carries it.
- Have the script's `RETAIL_LOCK` and the vectors fix that set as a test fixture, so
  that V19 and V22 do not change status when H0 fills it in.

**R23-M2. P6 and the spec's P6 disagree about an unreadable fixed-bit row under a
non-retail lock (P:1490 "a fixed row the host cannot read", unconditional; S:689 "a row
outside the walk (a fixed-bit row or a plan §3b revision row) that cannot be read under
its page's retail lock"; 06:55Z item C).**

- In the plan, any unreadable fixed row condemns (iii). In the spec, and literally in
  06:55Z item C ("an unreadable row on a page whose lock differs from the retail value
  is Refused"), it condemns only under the retail lock.
- The difference shows on real rows:
  - The page 1 and page 2 lock rows (0xf82 to 0xf85) are fixed rows on page 62.
  - Page 62's locks (0xffc and 0xffd) are revision bits.
  - So if they are unreadable under a non-retail page-62 lock, the plan condemns at
    P6, which is evaluated before P7, and the spec refuses at P7.
- For fixed rows on pages 1 and 2, a differing lock is itself a fixed-bit fault (P6), so
  the two agree there.
- The plan's version is stricter than the ruling. That is fail-safe, but it is a rule
  beyond 06:55Z.

Fix: choose one of these.
- Follow the ruling and the spec: "a fixed row the host cannot read under its page's
  retail lock".
- Or keep the plan's version, mark it RULE, and align S's P6.

**R23-M3. C10 and C11 omit the wipe, which the spec includes (P:1503-1504, S5 P:1567,
A9 P:1216; S:702-703).**

- S's rows read "Image check, or a payload write or wipe (§8 step 6)". P reads "a
  payload write (S5)" and "a step-6 payload write".
- The wipe also needs BOOTSEL on a board that has taken seeds, and if BOOTSEL is never
  seen again the payload stays in flash. That is the case C11's "destroy its flash chip"
  answers.
- The spec's wider wording goes slightly beyond 06:55Z item D's literal "payload write",
  but it follows that item's reasoning.

Fix:
- Add "or wipe" to C10, C11, S5's sentence and A9's C11 bullet.
- Add one C11 test at a wipe.
- Note in §10 that the wipe extends item D (or ask, if the extension is unwanted).

**R23-M4. P7's refusal for an unreadable row under a differing lock (V22) has no stated
permanence, and A7's guide text contradicts the spec's per-cause text (P:1491 outcome,
P:1112-1116, risk 9 P:1873-1877; S:690).**

- P7's outcome covers two cases:
  - "permanent for a white-label anomaly";
  - "for an id with no record, until a later signed Sitting release records it".
- The V22 case is neither: it has no id, and it is not a white-label anomaly. S says
  "for the other causes the refusal is permanent".
- A7's guide line gives every P7 refusal both sentences: "a later release may know it"
  and "if a later release still refuses it, take another". S gives "a later release
  may know" only for an id with no record, and "permanent, use another" for the other
  causes.
- R35-M10 asked that a permanent refusal not be told that a later release may lift it.
  The plan folded the reviewer's literal patch, and the spec folded the per-cause
  version.
- Risk 9 also lists only the two causes.

Fix:
- P7's outcome: "permanent for a white-label anomaly or an unreadable row under a
  differing lock".
- Change A7's guide sentence to the spec's per-cause text, so that the refusal screen
  knows its cause. This can be a variant field on the one A7 id, without a new id.
- Add the V22 case to risk 9.

**R23-M5. Severity records "every matching sub-id", but the online pick is one sub-id
(P:1426-1428, A7 P:1103-1111, A9 P:1210-1211).**

- The offline screen "shows the sub-id by name", and A7's online menu "asks for the
  sub-id": one pick.
- A9 then records "every sub-id ... on the registry entry", and A9 has no channel
  through which to learn them.
- The exposure does not suffer, because the widest window belongs to the most severe
  sub-id. But the plan's recording rule cannot be implemented as written.

Fix: choose one of these, and test it in A7 and A9.
- The offline row lists every matching sub-id, and the online pick accepts a set.
- Or state that A9 records the user's pick, and that the offline row lists the others
  for the user's record only.

**R23-M6. A9's new refusal of "an image-check result for a CHIPID the registry does not
hold as provisioned" collides with holders' engravers and with condemned CHIPIDs (A9
P:1187-1194, holder gates P:1232-1236; S:347-358, S:420-422).**

- A holder's engraver enters the creator's app only as "the holder's CHIPID report". No
  text records it as provisioned. Read literally, R35-M7's refusal then rejects every
  holder's image-check result, and the holder's step-9 gate can never open.
- On a CHIPID recorded condemned, A9 accepts "a further condemned outcome", but that
  CHIPID is not "held as provisioned", so a condemned image-check result is both
  accepted and refused.
- A Retired (P9) board "keeps the custody rule", but its codeless checks would be
  refused.

Fix:
- State that the holder's verified report creates a registry entry held as provisioned
  (holder-owned).
- Narrow R35-M7's rule to "a CHIPID with no registry entry".
- Say how a condemned outcome on a condemned CHIPID, and checks on a P9-retired CHIPID,
  are handled.
- Mirror this in S:420-422.

**R23-M7. The spec still removes the page-lock step when retail equals provisioned,
which contradicts 06:45Z item 2 as the plan folds it (S:552-557; P:423, P:1411-1413,
P:673-676).**

- P's §3b cell says that 06:45Z item 2 "replaces 04:15Z's removal of the step".
- S step 5 still says "if plan H0 confirms their retail values equal the provisioned
  ones, this step is removed (04:15Z)". It then adds "if H0 finds the sequence has no
  lock step where one is needed ... a spec change adding the step".
- So the spec keeps the removal, and the plan has dropped it.
- A spec change that "adds" a lock step whose values equal retail would be a no-op. So
  the step only has meaning if its provisioned values differ from retail. This feeds
  R23-I1's definition of the complete sequence.

Fix:
- Strike the 04:15Z removal sentence from S step 5, through a cross-file ask.
- In P's H0 Done-when and S4's Order paragraph, state that the spec change chooses
  provisioned lock values that differ from the retail ones.

**R23-M8. Since a codeless check never resets a window, the exposure question needs to
name where its window starts (A9 P:1208-1210, codes paragraph P:1463-1466; S:648-650,
S:671-675).**

- On the interpretive point, the worker's reading is sound and literal. 06:55Z item B
  starts every window at "the last check whose code and typed id were both accepted",
  and a check with no code has no code to accept. Not resetting the window is also the
  fail-safe direction.
- But the question text says "since the last passing check". A user who has just
  passed the custody rule's codeless check will take that check as the start, and may
  answer "No" about a custody loss that falls before it but inside the real window.
  That answer clears exposure the rule meant to ask about.

Fix:
- A9 and U3 show the start of the window in the question: the session number and date
  of the last check whose code and id were both accepted, or "since provisioning".
- Add an A9 test with a codeless check inside the window.
- Mirror this in S's question text.

## Nit

- **R23-N1.** §3b P:435 "The precheck evaluates the fixed bits first (S4 rows P4 to
  P6)". P5 is not a precheck row. Write "rows P4 and P6", as S:519 and S4's Order
  paragraph do (R35-N1).
- **R23-N2.** "Retired" in the image-check severity order (P:1424; S:661) can never
  apply among C2 to C9. Only C11 retires, and C11 is a BOOTSEL row that is decided
  before anything is read. Drop it, or write "(only C11, which is decided before C2)".
- **R23-N3.** C3's condition (P:1496) says "the id typed online with the code". A9 and
  06:55Z item E also compare a holder's id and an id typed alone. Write "the id typed
  online (with a code, beside a holder's code, or alone)", as S:695 does.
- **R23-N4.** "C7 and C9 decide ... before C4" (P:1425) is in the plan only. S:662-663
  says only "when no condemning row applies". On the interpretive point the reading is
  sound: C7's exposure question is the fail-safe side, and C9's wipe is harmless. Mirror
  it in S so that the two orders are the same.
- **R23-N5.** C11's "disposed of by destroying its flash chip" (P:1504, A9 P:1182) is
  marked *default* in S:714. On the interpretive point it is sound: the payload stays in
  flash with no way to wipe it, and the text matches the condemned text. Carry the
  *default* mark in P too, or cite 06:30Z item 3 together with R35-M6 as its source.
- **R23-N6.** P9 (P:1493) omits "a `KEY_VALID` bit ... that reads back wrong", which
  S:692 lists. It also omits S's rule that "an intended flag bit missing in one copy is
  written again and re-read, not an outcome". Align the condition.
- **R23-N7.** §0's spec row (P:53) still describes draft 22 only up to the 06:30Z fold
  at 15a4b54. Add "06:45Z and 06:55Z folded at 261d588", since S4's table now claims to
  mirror that state.
- **R23-N8.** The script's `retail_lock` reads an unreadable lock row as 0
  (`rows.get(a, 0) or 0`), so with `RETAIL_LOCK` empty an unreadable lock counts as
  "retail". §3b does not state this case. Say so in §3b (a lock row the host cannot
  read counts as differing, or as retail), and make the script agree.

## The interpretive points

| Point | Verdict |
|---|---|
| Retail lock value on pages provisioning never writes = H0's recorded retail read (vectors use 0) | Sound. It needs a definition across recorded revisions and a shipped source (R23-M1) |
| C7 and C9 decide only when no condemned row applies, and before C4 | Sound (fail-safe). Mirror it in the spec (R23-N4) |
| P8 has no online pick | Sound: no CHIPID was read, the board never had seeds, and nothing can be recorded |
| C11: "disposed of by destroying its flash chip" | Sound: the payload is unwipeable. The spec marks it *default* (R23-N5) |
| #1 excluded from S4's real-board run | Sound, though stricter than needed: once 06:45Z item 2 adds a lock step, #1 is still a prefix. #2 and #3 also already hold slot 1's key and valid bit, so the key-burn rows run on a real board only if the bought sealed unit is used. S4's Done-when does not need them on a real board |
| Codeless image checks do not reset exposure windows | Sound (06:55Z item B's literal "code and typed id"). The question must name its start (R23-M8) |
| P6 condemns an unreadable fixed row whatever its page's lock | RULE: stricter than 06:55Z item C and different from S's P6 (R23-M2) |

## Notes (no finding)

- 06:45Z item 3 with its clarification is folded correctly. At the precheck, every
  walked-row fault is P7. P6's (iii) covers only rows outside the walk. At the image
  check, every unreadable row is (iii), through C2 or C8.
- 06:55Z item A's set "C2, C3, C5 to C9" is stated as "every row from C2 to C9". C4
  must be evaluated anyway for "revision unknown" to sit last, so the two are the same.
- 06:55Z item B (seeds marked before the comparison) and item E (a holder's id, an id
  typed alone) are in A9 with tests. Item F (buffer-cap overrun) appears nowhere in the
  body.
- A7's menu ids equal S4's A7 id column exactly. Each is spelled once, and "—" means no
  pick.

Tally: 0C/1I/8M/8N
