# walk1 nits: whole-diff r1 fold (I-1, I-2)

Implementer: Opus, high effort, one implementer, unattended. Branch
`fix/walk1-nits` (PR #41), worktree `/scratch/code/shibboleth/rw-fix-walk1-nits`,
target `/scratch/code/shibboleth/rw-fix-walk1-nits-target`, logs
`/scratch/code/shibboleth/rw-walk1-nits-logs/fold1/` and `gate-fold1/`.

- Review: `design/agent-reports/whole-diff-walk1-nits.md` (0 C / 2 I / 3 M / 1 N), committed in 326bb3c.
- Fold commit: 60591ab (gate summary in its message).
- This report, in a commit of its own.

## I-1: a step opens at its first line on first open and on crossing 960 px

- **Fix** (ui/round/create.slint `CreateScreen`, ui/round/restore.slint `RestoreScreen`):
  - One function, `to-step-top`, sets the page's `content-y` to `-step-top`
    (`step-top` is `steps.y` when narrow, else 0) and records it in `placed-top`.
  - It runs from `init`, `changed step` and `changed narrow`.
  - Measured (a `debug()` probe): when `init` and `changed narrow` run, `steps.y`
    still reads 0, because the stacked rail is laid out a pass later. So
    `changed step-top` calls `to-step-top` again when the page is still where
    `to-step-top` put it (`abs(content-y + placed-top) < 0.5px`). A page the
    holder has scrolled stays where it is.
- **Focus clear of the status bar** (ui/round/parts.slint `GuardedField`):
  - Slint 1.18.1 scrolls only until the text input is flush with the page's edge.
    On a multi-line field the frame and its ring reach 14 px past that (10 px
    padding plus the 4 px ring). That is the reviewer's "ring 14 px under the
    status bar".
  - On focus, the field now reports its frame through `PanelFocus`, and
    `RoundPage` keeps the frame 8 px inside the page.
  - New `in-page` property, default true. It is false on the two save
    dialogs' fields (Create, Send), so the page under a dialog does not scroll.
- **Row** `walk1_n1_steps_open_at_top` (crates/mr-gui/tests/round_screens.rs), new cases:
  - First open at 360x560 and 959x625. The window is sized first, then the
    screen is opened from the start screen.
    - Create opens on step 1: "Setup" at the top, then Tab to "Guided" with
      every ring in view.
    - Restore, Synced, opens on step 2: "Card" at the top, then Tab to "Card
      strings" with every ring in view.
  - Crossings: Create step 4 Minted ("Check and mint") and Restore step 5
    Checked ("Check").
    - Scrolled down at 1512x700, then resized to 360x560 or 959x625: the
      heading is at the top.
    - Scrolled down again, then resized back to 1512x700: the heading is at
      the top.
  - A scrolled Create step at 959x625, resized to 360x560 (still narrow; the
    rail rewraps): it stays scrolled.
- **RED on 326bb3c** (the fold's tests on the old code; log `fold1/red.log`): walk1_n1 FAILED with
  ```
  Create at 360x560: first open: 0 step headings in view (none: the page is scrolled past it)
  Restore at 360x560: first open: "Card" opens with its heading at y 431, the page's top at 86
  Create at 959x625: first open: 0 step headings in view (none: the page is scrolled past it)
  Restore at 959x625: first open: "Card" opens with its heading at y 431, the page's top at 86
  Create, 1512x700 and 360x560: narrowed: 0 step headings in view (none: the page is scrolled past it)
  Restore, 1512x700 and 360x560: narrowed: 0 step headings in view (none: the page is scrolled past it)
  Create, 1512x700 and 959x625: narrowed: 0 step headings in view (none: the page is scrolled past it)
  Restore, 1512x700 and 959x625: narrowed: 0 step headings in view (none: the page is scrolled past it)
  ```
  The ring part fails without the focus report (mutant below):
  `Tab 8: the ring on "Card strings" at (16.0, 398.0, 328.0, 103.0) is outside the content area 86..487`.
  The "stays scrolled" case passes on the old code, which never re-scrolls. It
  guards the new follow handler.

## I-2: Refresh's reason line shown while a job runs

- **Row** `walk1_n2_not_reachable_text_once_on_the_page`, new case: a held Refresh.
  - Balance with amounts, Refresh pressed, held at its `getblockchaininfo`
    (the 4th).
  - Receive at an address, Refresh pressed, held at the 5th.
  - Each asserts that the in-place text is not the job's line, that Refresh's
    description is the job's line, and that the line is a page Text exactly once.
- **Reviewer's mutant B** (both `set_refresh_reason_shown` and
  `set_recv_refresh_reason_shown` forced false; log `fold1/mutant-B.log`) is now killed:
  ```
  Balance, a held job: Refresh's reason line "Refugium is reading this setup's amounts from Bitcoin Core." 0 times on the page
  Receive, a held job: Refresh's reason line "Refugium is finding an unused address." 0 times on the page
  ```
- No code change. The row passes on 326bb3c and on the fold.

## Mutants on the fold (each applied, walk1_n1 run, restored; logs `fold1/mut/`, `fold1/mut2/`)

| Mutant | Result |
|---|---|
| no `changed narrow` (both screens) | killed (narrowed: 0 headings in view) |
| no `changed step-top` follow | killed (first open, as RED) |
| follow without the scrolled guard (`if (true)`) | killed (the scrolled step jumped back to its top) |
| no `GuardedField` focus report | killed (ring on "Card strings" outside 86..487) |
| no `changed step` | killed (Continue to step 5: 0 headings in view) |
| no `init` | SURVIVED: equivalent under Slint 1.18.1 |

- Why `no init` survives: `init` reads `steps.y` as 0 and so sets
  `content-y = 0`, the default. The first open is carried by the
  `step-top` follow. `init` is kept as the brief says. It matters only if a
  later Slint resolves the layout before `init`, and then the follow sees no
  change.
- `in-page: false` on the dialogs has no row. It is defensive: there is no case
  where a dialog field's frame falls outside the page band.

## FOLLOWUPS

- `walk1-nits-provisional`:
  - D24-E8 (N-6) and D24-E9 (N-7) are marked RATIFIED (Brian 2026-10-21,
    "N6,7 ratified").
  - STOP 1 option A stays PROVISIONAL (owed-to-brian).
- New `walk1-nits-whole-diff-deferred-minors` (deferred-minor, ownerless):
  r1's M-1, M-2, M-3 and N-1.
- Not changed, per the brief's "fold exactly": the spec's errata text and the
  code comments (job.rs "erratum D24-E9, PROVISIONAL") still say PROVISIONAL
  for E8 and E9. This is the same kind of drift as r1's M-2.

## Gate (on 60591ab's tree, clean; `gate-fold1/`, script `gate-fold1.sh`)

```
fmt exit=0 (1s)
nextest exit=0 (212s)
doc exit=0 (4s)
clippy exit=0 (33s)
clippy-win exit=0 (33s)
deny exit=0 (1s)
codec exit=0 (0s)
codec-self exit=0 (1s)
unwrap exit=0 (56s)
xvfb exit=0 (35s)
regtest31 exit=0 (13s)
regtest26 exit=0 (4s)
regtest-clippy exit=0 (0s)
tree exit=0 (0s)
toml exit=0 (0s)
new-rows exit=0 (61s)
changed-rows exit=0 (6s)
patch-diff exit=0 (0s)
nix-build exit=0 (223s)

nextest:  Summary [  76.740s] 516 tests run: 516 passed (1 slow), 5 skipped
new-rows: Starting 6 tests across 1 binary (20 tests and 48 binaries skipped)
new-rows: Summary [  25.705s] 6 tests run: 6 passed, 20 skipped
changed:  Starting 10 tests across 4 binaries (109 tests and 45 binaries skipped)
changed:  Summary [   5.162s] 10 tests run: 10 passed, 109 skipped
xvfb:     Summary [  15.544s] 5 tests run: 5 passed, 0 skipped
regtest: Core 310100: 13 of 13 rows passed
regtest: Core 260000: 2 of 2 rows passed
nix-build: /nix/store/c35mspypf0zknfld8dcwz1xhjgm1ygwm-mr-gui-portable-0.1.0-dev
```

- The fold changes two rows, walk1_n1 and walk1_n2. Both are among the 6
  new rows, run by exact name: 6 matched, 6 passed.
- The fold commit was made first (c42a25b) and gated on its clean tree. Its
  message was then amended with this summary (60591ab, the same tree, before
  any push).
- The `windows` and `g13` jobs run on PR CI.

## `git diff --stat 326bb3c..60591ab`

```
 crates/mr-gui/tests/round_screens.rs | 195 +++++++++++++++++++++++++++++++++++
 crates/mr-gui/ui/round/create.slint  |  23 ++++-
 crates/mr-gui/ui/round/parts.slint   |  13 +++
 crates/mr-gui/ui/round/restore.slint |  22 +++-
 crates/mr-gui/ui/round/send.slint    |   1 +
 design/FOLLOWUPS.md                  |  16 ++-
 6 files changed, 264 insertions(+), 6 deletions(-)
```
