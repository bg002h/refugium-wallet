architect s5-r3: 2 answered; 0 prior rulings changed

# S5 spec r3: architect ruling on I-2 and I-3 (head 9089cab)

Inputs: design/agent-reports/review-w14s2-s5-spec-r3.md:65-90; spec
design/SPEC_w14s2_s5_seeds.md at 9089cab; S4 spec:554-584; code
crates/refugium-view/src/create/menu/seeds.rs:9-16,80-140; mnemonic-toolkit
origin/master (README.md:18-62, scripts/install.sh:52, CHANGELOG.md "[0.11.0]");
mnemonic-refugium origin/master README.md:27-49. I-1, the Minors and the Nits are
not touched (the controller's). No edit overlaps I-1's anchors: my new cmd row is
S5-C00 (I-1 takes S5-C10) and is placed before S5-C01, not after S5-C09.

## I-2: where `mnemonic` comes from, and which version. Ruling: option (a)

The lead text names the program, the least version (0.106.0) and its source (the
mnemonic-toolkit README's Install section, `--only mnemonic`), and S5-6 prints one more
command, `mnemonic --version`, run by a new cmd row S5-C00. It also tells the holder
that "not found" means a missing program, not wrong words.

Why. (a) adds one sentence group and one command line. (b) would make the GUI
start a process and add a state with its own texts and tests. The GUI starts no
process today: mr-codec runs in-process (CLAUDE.md "worker threads ... threads, not
processes"). (c) means shipping and pinning a second binary. Both cost more build than
(a), and neither helps the holder more than the check command does. Facts, run or read:
- `mnemonic --version` prints exactly `mnemonic 0.106.0` and exits 0. On a computer
  without it, `env PATH=/usr/bin:/bin bash -c 'mnemonic --version'` prints
  `bash: line 1: mnemonic: command not found` and exits 127.
- `final-word` first shipped in 0.11.0 (toolkit CHANGELOG "## mnemonic-toolkit [0.11.0]
  — 2026-05-14 / New feature: `mnemonic final-word`"). The gate runs 0.106.0 only, so
  0.106.0 is the least version the spec can vouch for. The toolkit installer pins
  `mnemonic-toolkit-v0.106.0` (install.sh:52). "Or later" is needed because the
  installer's pin moves, and an exact pin would leave a fresh install stuck.
- The source is real and public. `gh repo view bg002h/mnemonic-toolkit` reports PUBLIC,
  and README.md:56-61 installs `mnemonic` alone with `--only mnemonic`. mr and rw are
  PRIVATE, so the page names the toolkit's own source. I put no install command on the
  page: the gate cannot run it, because it would install a binary, and a printed command
  must be one the gate runs.
- The misleading remedy reviewer I-2 names: the record command's "the file's words are
  wrong" (S5-7). Under the new line, "not found" means the program is missing and the
  words are fine. The record remedy itself stays as I-1 leaves it.

Changes: Edits 1 to 4 (Pins, lead text with the `version` gui-cmd, test row, cmd row
S5-C00). Fold: yes, by the controller.

RED row: cmd-row S5-C00 (`uses version`, `exit 0`, `out mnemonic 0.106.0`). It is RED
on a computer without the program (exit 127, above) and GREEN with 0.106.0. The gate
shows it can fail: planting `out mnemonic 0.105.1` makes the gate fail this row (output
below). Test s5_make_commands asserts the program line and the `mnemonic --version`
line above the first seed's commands. It is RED until built (the test does not exist).

## I-3: what happens to a person's only seed when its kind changes. Ruling: option (B)

Identity is (person, kind), with one exception. When a change leaves a person with one
seed other than an emergency key, as before, and only that seed's kind changed, it is
the same seed. It keeps its letter, and each seat it fills at the same index keeps its
key field. A change from one seed to two, or from two to one, keeps the seed whose kind
stays. The other seed is new, or it is gone.

Why:
1. **The holder would not see the change.** A person with one seed keeps the title
   "<row title>'s seed" whatever its kind (S5-3 Titles, spec:133-136). Under (A), Dave's
   block would look the same while its letter jumped (G to B in the test below) and its
   key field cleared. Dave already made seed-G.txt, so the page would then ask for a
   second seed he does not need, and leave seed-G.txt behind under a free letter. That
   misleads, and it adds steps.
2. **The kept key stays correct.** A seat's record depends only on the seed and the seat
   index, `m/270028'/<c>'/<i>'` (S5-7). Kind plays no part in it, so a kept field is
   still the right key. Row S5-M04 mints cosigner and heir seats with records made that
   way, and the gate passes it.
3. **It keeps today's code.** Today's `SeedId { person, emergency }` (seeds.rs:11-16)
   already makes a person's one main seed survive a role change. (B) keeps that and adds
   the kind only where S5 needs two seeds. S4-7's "same person and kind, main or
   emergency" (S4 spec:579-580) is read with S5's kinds, recorded as erratum S5-E8.
4. **No mr refusal can follow.** The letter stays unique on the card (S5-4), and a
   one-seed person lists that seed in each role's value as today (S5-3 "The request").

Changes: Edits 5 to 9 (S5-3 Identity paragraph, the S5-4 pointer, the S5-7 key-field
sentence, erratum S5-E8, the s5_role_seeds row). Fold: yes, by the controller.

RED row (s5_role_seeds, new cases). Alice is Creator and Dave is Heir-only, both on one
Multisig. The default letters are A and B. Set Dave's seed to G and paste a record
into seat 1.
- Tick Co-signer for Dave. GREEN: one seed, "Dave's seed", letter G, and seat 1's field
  still holds the record. RED, on a build that keys seeds by (person, kind) alone: letter
  B and seat 1's field cleared. Untick it again: GREEN keeps G and the field.
- Add a Primary heir path holding Dave to that refuge (his Heir seed now fills seats 1
  and 2), fill seat 2's field, then tick Co-signer. GREEN: two seeds, "Dave's
  Co-signer seed" B and "Dave's Heir seed" G. Seat 1's field (now the Co-signer seed) is
  cleared, and seat 2's field (the Heir seed, letter G) is kept.

## Appendix A: ordered edits

### Edit 1: design/SPEC_w14s2_s5_seeds.md
~~~~text
`mnemonic 0.106.0`. rw pins mr-codec by rev in `Cargo.lock`; this delta needs no mr
change.
~~~~
~~~~text
`mnemonic 0.106.0`, the least version §S5-6's lead text names (the toolkit installer's
pin, mnemonic-toolkit-v0.106.0; no older version is run). rw pins mr-codec by rev in
`Cargo.lock`; this delta needs no mr change.
~~~~

### Edit 2: design/SPEC_w14s2_s5_seeds.md
~~~~text
into its own file, named by its letter (seed-B.txt for letter B), typed into the
terminal, never on a command line."
~~~~
~~~~text
into its own file, named by its letter (seed-B.txt for letter B), typed into the
terminal, never on a command line."

**The program** (architect s5-r3 I-2; once, under the lead text), drafted: "These
commands use the `mnemonic` program, version 0.106.0 or later. Check it first; this
prints `mnemonic` and its version:"
```gui-cmd version
mnemonic --version
```
"If the terminal says `mnemonic` is not found, or the version is older, install it from
mnemonic-toolkit (github.com/bg002h/mnemonic-toolkit, the Install section of its README;
`--only mnemonic` installs this program alone), then check again. A command that says
`mnemonic` is not found has not read your seed's file: your words are not wrong." Run
with 0.106.0 it prints `mnemonic 0.106.0` and exits 0 (row S5-C00).
~~~~

### Edit 3: design/SPEC_w14s2_s5_seeds.md
~~~~text
| s5_make_commands | §S5-6: each command line, with `<L>` put in, per seed in order; the lead text |
~~~~
~~~~text
| s5_make_commands | §S5-6: each command line, with `<L>` put in, per seed in order; the lead text; the program text and `mnemonic --version` once, under the lead text and above the first seed's commands |
~~~~

### Edit 4: design/SPEC_w14s2_s5_seeds.md
~~~~text
used by at least one row, and runs the command text with the values put in.
~~~~
~~~~text
used by at least one row, and runs the command text with the values put in.

```cmd-row S5-C00 the program's version
uses version
exit 0
out mnemonic 0.106.0
```
~~~~

### Edit 5: design/SPEC_w14s2_s5_seeds.md
~~~~text
**The request** (replaces S4-8's role-value letters, at design/SPEC_w14s2_s4_create.md:646 "each value of one person lists the same letters"): each `role` value lists only the letters of
~~~~
~~~~text
**Identity** (architect s5-r3 I-3). A seed is its person and its kind: Creator,
Co-signer, Heir or emergency key. One case differs: when a change leaves a person with
one seed other than an emergency key, as before, and only that seed's kind changed (a
Co-signer tick added or removed), it is the same seed. It keeps its title (one seed has
today's title), its letter (§S5-4) and, at each seat index it still fills, its key field
(§S5-7); a seat's record depends on the seed and the index only
(`m/270028'/<c>'/<i>'`), not on the kind. When a change gives a person a second seed or
takes one of two away, the seed whose kind stays is the same seed; the other is new (it
takes the default letter) or gone.

**The request** (replaces S4-8's role-value letters, at design/SPEC_w14s2_s4_create.md:646 "each value of one person lists the same letters"): each `role` value lists only the letters of
~~~~

### Edit 6: design/SPEC_w14s2_s5_seeds.md
~~~~text
**Defaults.** Today's rule stands (at design/SPEC_w14s2_s4_create.md:554 "**Letter defaults.**"): a seed with no letter starts on the first letter, from A, that no other seed has; a seed keeps its letter while it lasts. A is
~~~~
~~~~text
**Defaults.** Today's rule stands (at design/SPEC_w14s2_s4_create.md:554 "**Letter defaults.**"): a seed with no letter starts on the first letter, from A, that no other seed has; a seed keeps its letter while it lasts (which seed is the same seed: §S5-3's Identity). A is
~~~~

### Edit 7: design/SPEC_w14s2_s5_seeds.md
~~~~text
**Key fields after a change** (S4-7's rule) also holds for a letter change: a seat's key
~~~~
~~~~text
**Key fields after a change** (S4-7's rule) reads "same seed" as §S5-3's Identity: a
person's one seed whose kind changes is the same seed, so a seat it still fills at the
same index keeps its key field. The rule also holds for a letter change: a seat's key
~~~~

### Edit 8: design/SPEC_w14s2_s5_seeds.md
~~~~text
- No spec text affected: Q1 (shape), Q3b (no spec text said order never matters), Q6 (no S5 text; binds the grown-seed stage), Q13 (§4.3's EDGE text stands; the GUI line is new), Q15.
~~~~
~~~~text
- **S5-E8 (architect s5-r3 I-3).** S4-7's key-field rule, "same person and kind, main or emergency" (at design/SPEC_w14s2_s4_create.md:580 "kind, main or emergency"): the kinds are now Creator, Co-signer, Heir and emergency key, and a person's one seed whose kind changes is the same seed (§S5-3's Identity). Why (architect): a one-seed person's title shows no kind, so a new letter and a cleared field would change a block that looks the same, and the seat's record does not depend on the kind.
- No spec text affected: Q1 (shape), Q3b (no spec text said order never matters), Q6 (no S5 text; binds the grown-seed stage), Q13 (§4.3's EDGE text stands; the GUI line is new), Q15.
~~~~

### Edit 9: design/SPEC_w14s2_s5_seeds.md
~~~~text
| s5_role_seeds | §S5-3: the seat-to-seed table row by row; Dave Co-signer and Heir on a Multisig and a Primary heir path gets two seeds, ordered and titled; on only a Primary heir path, one seed with today's title; an Heir-only person on a Multisig uses their Heir seed |
~~~~
~~~~text
| s5_role_seeds | §S5-3: the seat-to-seed table row by row; Dave Co-signer and Heir on a Multisig and a Primary heir path gets two seeds, ordered and titled; on only a Primary heir path, one seed with today's title; an Heir-only person on a Multisig uses their Heir seed; Identity: Alice (Creator) and Dave (Heir only) on one Multisig, Dave's seed set to G and seat 1's field filled, then Co-signer ticked: one seed "Dave's seed", letter G, seat 1's field kept (a seed keyed by person and kind alone gives B and a cleared field), and the same after the tick is removed; with a Primary heir path in that refuge holding Dave too (his Heir seed then fills seats 1 and 2) and seat 2's field filled, the tick gives "Dave's Co-signer seed" B and "Dave's Heir seed" G, seat 1's field cleared and seat 2's kept |
~~~~

## Dry-run and gate (scratch copy `.dry-s5r3/`, `git archive 9089cab`, removed after)

`apply-architect-appendix.py --dry-run` on the copy:

```text
Edit 1: design/SPEC_w14s2_s5_seeds.md: would apply
Edit 2: design/SPEC_w14s2_s5_seeds.md: would apply
Edit 3: design/SPEC_w14s2_s5_seeds.md: would apply
Edit 4: design/SPEC_w14s2_s5_seeds.md: would apply
Edit 5: design/SPEC_w14s2_s5_seeds.md: would apply
Edit 6: design/SPEC_w14s2_s5_seeds.md: would apply
Edit 7: design/SPEC_w14s2_s5_seeds.md: would apply
Edit 8: design/SPEC_w14s2_s5_seeds.md: would apply
Edit 9: design/SPEC_w14s2_s5_seeds.md: would apply
9 edits would apply, 0 prose
```

Applied to the copy (`9 edits applied`, exit 0), then
`bash scripts/s5-spec-gate.sh .dry-s5r3/design/SPEC_w14s2_s5_seeds.md`, exit 0,
`ok   cmd-row S5-C00`, last line:

```text
cites 25, W 10, U 5, mr rows 6, gui-cmds 6, cmd rows 10, failures 0
```

(At head: `cites 24, ..., gui-cmds 5, cmd rows 9, failures 0`. The new erratum cite,
gui-cmd and cmd row are the three increases.) A planted fault, with S5-C00's `out` set
to `mnemonic 0.105.1`, makes the gate exit 1:

```text
FAIL cmd-row S5-C00: out not printed: 'mnemonic 0.105.1'; stdout is not exactly the out lines: 'mnemonic 0.106.0\n'
cites 25, W 10, U 5, mr rows 6, gui-cmds 6, cmd rows 10, failures 1
```

Applying this appendix together with I-1's fix: I-1's cmd row is S5-C10 and goes after
S5-C09. Its anchors (step 2's remedy, step 3, the record command) are separate from Old
blocks 1 to 9. The one shared paragraph is S5-7's "Key fields after a change", which I-1
does not edit.

## Essential files

- design/SPEC_w14s2_s5_seeds.md:44-47, 107-155, 160, 206-214, 287-296, 413-418, 499-512, 530-545
- design/SPEC_w14s2_s4_create.md:554-584
- crates/refugium-view/src/create/menu/seeds.rs:9-16, 80-140
- design/agent-reports/review-w14s2-s5-spec-r3.md:65-90

Counts: 2 answered (I-2: option a; I-3: option B); 0 prior rulings changed; 9 edits; 0C/0I/0M/0N new findings.
