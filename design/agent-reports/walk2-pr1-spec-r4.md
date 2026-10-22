# Walk-2 PR 1 spec review r4 (fold-scoped: `git diff 3e671ad..57355e2`)

Reviewer: Opus, medium. Head reviewed: 57355e2 (r3 fold, authored by the
coordinator, Opus). Scope: r3 I-1 closure, new C/I in the touched text, and the
faithfulness of the deferred r3 M-1 entry. Counts: **0 C / 0 I / 0 M / 1 N.**

## The one question

Yes. The fold applies r3 I-1's fix text exactly, closes the gap, and adds no C or I.
The deferred M-1 entry is faithful.

- **Fix text, header item 8** (`design/SPEC_ui_refugium_wallet.md` L589-591): "A
  second assertion fails when any `.slint` file under `ui/` (`widgets.slint`,
  `shell.slint`, `round/`, `wizard/`, `dashboard/` and the rest) holds a
  `read-only: true` `TextInput` outside the listed components, other than
  `PanelRow`'s disabled band." This is r3's replacement word for word, and the rest
  of the sentence is unchanged as r3 asked.
- **Fix text, FOLLOWUPS `walk2-pr1-build-impact` line 8** (L1191): the same sentence,
  word for word. The old sentence is gone. Only this one line changed.
- **No stale copies.** A grep of `design/*.md` for `ui/shell.slint` and "second
  assertion" finds only the two new sentences and an unrelated `Footer` cite (spec
  L559). No other rule quotes the old scope.
- **Gap closed.** `crates/mr-gui/ui/` holds `app.slint`, `bridge.slint`,
  `message.slint`, `shell.slint`, `start.slint`, `theme.slint`, `widgets.slint` and
  the dirs `dashboard/`, `round/`, `screens/`, `wizard/` (plus `fonts/`, `img/`, no
  `.slint`). "Any `.slint` file under `ui/`" reaches all of them, so a selectable
  `ActionNotice` in `widgets.slint` (or a notice anywhere else) that is left off the
  test's list now fails the second assertion. The parenthesis is a non-exhaustive
  list ("and the rest"), so `screens/` and the top-level files are not left out.
- **Today's tree still passes.** `grep -rn "read-only: true" crates/mr-gui/ui` finds
  only `round/parts.slint` L185 (`SelectableText`), L230 (`PanelRow`'s band) and
  L263 (`PanelLines`): two listed components and the exempt band.
- **Deferred M-1 entry** (FOLLOWUPS `walk2-pr1-spec-r3-deferred-minors`): status
  `deferred-minor`, owning phase ownerless, source cites the r3 report with "full
  text there". Its summary keeps r3's fact (settings.json wins over `server=1`),
  cites (`optionsmodel.cpp` L216-217, L679-683), grade reason (fails closed) and
  remedy (put the checkbox route first if reworded). It drops r3's two listed
  conditions, but points to the report for them. Faithful.

## Nit

- N-1 [fold, 57355e2] The two new header lines (spec L589-590) are 102 and 124
  characters wide, against the ~88 of the rest of the blockquote. It renders the
  same; rewrap when the text is next touched.

## Advice lens

The fold changes a test rule, not advice text. It prints no command and no
holder-facing text. Nothing to follow.

## Deferred minors re-graded

The fold touched item 8 and added the r3 M-1 entry. No open `deferred-minor` item
quotes item 8's guard sentence. r3 M-1 itself is unchanged in grade (Minor: fails
closed, two unusual conditions).

## Fold accounting

r3 had 0 C / 1 I / 1 M / 0 N. The fold 57355e2 (coordinator, Opus) transcribed r3
I-1's fix text verbatim and deferred M-1. The one r4 finding (N-1) came from that
fold: the fix text was pasted without rewrapping.
