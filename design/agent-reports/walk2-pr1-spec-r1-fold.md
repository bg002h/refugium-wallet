# Fold: walk-2 PR 1 spec, review r1 (1 C / 3 I folded; 5 M / 4 N filed)

- Author: Opus, high effort (spec author doing the fold).
- Input: `design/agent-reports/walk2-pr1-spec-r1.md` (persisted at eed654b, unedited).
- Fold commit: dd78eae (`design/SPEC_ui_refugium_wallet.md`,
  `design/SPEC_framework_slint.md`, `design/FOLLOWUPS.md`).
- Each finding's Slint 1.18.1 fact was re-read in the cargo registry sources and
  run in my own probe (below) before its fix text was adopted. Every fact held.
- New tags read `[walk2 r1 X]`, since "review r1 I-n" already names an older review
  in the UI spec.

## Findings

- **C-1 folded** as the reviewer's fix text. §5.5 adds "A block always shows its
  value…": every block restores its text in `edited` and in a `changed` callback on
  its value. The framework row gains the middle-click fact (`items/text.rs` L954-968,
  `insert` L1943-1987). Header Build impact item 8 and FOLLOWUPS
  `walk2-pr1-build-impact` item 8 are new, with the test row
  `selectable_text_middle_click_keeps_value` (its own binary and platform; the
  testing backend ignores the selection clipboard, `testing_backend.rs` L238-250).
- **I-1 folded**, decided as the reviewer recommends: pages keep drag-to-scroll.
  §5.5 now has "Mouse selection on a page that scrolls", and "(press and drag)"
  points to it. A quick drag pans. A press held still for half a second and then
  dragged selects. Double-click and triple-click select a word and a paragraph, and
  Tab plus select-all selects a whole block. On a page that cannot scroll, a drag
  selects at once. Citations: `items/flickable.rs` L382-386, L710-714, L739-750,
  L797-816. The framework row says the same. Test rows
  `selectable_text_quick_drag_pans` and `selectable_text_held_drag_selects` are in
  build impact item 7. This is **PROVISIONAL owed-to-brian, P-18b** (new). Reason:
  Brian scrolls by dragging, and the alternative (`mouse-drag-pan-enabled: false`)
  would leave only the wheel and Tab to scroll.
- **I-2 folded** at all the places that state the exception: §4.2.1 "Node not
  reachable", the status-bar paragraph, §12.1 row E18, header D24-E14 (rule and Why),
  build impact item 3, its FOLLOWUPS line, and the closed
  `gui-d23-8-fold-stop-1-spec-text` line. Each now reads "the Node screen and Restore
  step 1" ("or … is shown"). The parenthesis "(both show the Node form …)" is added.
  Not provisional: this is E14's own reason, applied to the second screen that shows
  the same form (`restore.slint` L427-431, `shell.slint` L337-346, re-read).
- **I-3 folded** as the reviewer's fix text. §5.5 names the Node form's blocks
  exactly, makes the status bar's state text a block, says any other borderline text
  is a stop to Brian, and says a block keeps its font, size, colour and icon (checked
  against `parts.slint` `SelectableText` and `PanelLines`). Build impact item 7 gains
  the named-blocks table and the Tab-stop count. P-18's FOLLOWUPS line records the
  Node form list. This is inside P-18's existing scope, so it is not a new
  provisional item.
- **M-1 to M-5, N-1 to N-4: not folded.** They are filed under FOLLOWUPS
  `walk2-pr1-spec-r1-deferred-minors` (deferred-minor), with the ungraded design
  concern (a Tab stop per value on Balance and Send) as one line there.

New PROVISIONAL items: 1 (P-18b). Findings not folded: none of C/I.

## Probe (own, scratchpad `probe-fold`, `slint =1.18.1`, software renderer, `--offline`, repo Cargo.lock)

The platform's selection clipboard holds `EVIL`. Paste case: a read-only multi-line
`TextInput { text: root.value }`, middle-clicked at (50,10), then the value is set to
`bc1qNEWVALUE`. With `restore=true`, the block uses `edited => { self.text = root.value; }`
and `changed value => { input.text = root.value; }`. Drag cases: a 400x200 Flickable
holding a 180 px read-only TextInput, with content height 1000 (scrolls) or 0 (cannot
scroll). The drag goes from (10,150) to (50,70) in 8 moves. Held = 600 ms still
before moving.

```
paste restore=false: before=bc1qREALADDRESS after-middle-click=bc1qREAEVILLADDRESS after-value-change=bc1qREAEVILLADDRESS
paste restore=true: before=bc1qREALADDRESS after-middle-click=bc1qREALADDRESS after-value-change=bc1qNEWVALUE
drag content=1000 held=false: content-y=-80 focused=false anchor=0 cursor=0
drag content=1000 held=true: content-y=0 focused=true anchor=51 cursor=36
drag content=0 held=false: content-y=0 focused=true anchor=51 cursor=36
sideways quick drag content=1000: content-y=0 focused=true anchor=1 cursor=1
double-click gap=0ms content=1000: content-y=0 focused=true anchor=0 cursor=4
double-click gap=60ms content=1000: content-y=0 focused=true anchor=0 cursor=4
double-click gap=120ms content=1000: content-y=0 focused=true anchor=0 cursor=4
```

The sideways drag selected nothing in the probe. Its synthetic events arrive inside
the Flickable's 100 ms forward delay, so the spec makes no claim about sideways
drags.

## Gate (run once on the fold tree, outputs captured to files)

- `python3 design/agent-reports/ui-spec-create-restore-cite-check.py`: exit 0,
  `mr citations: 53, misses: 0`, `rpc misses: 0`.
- `cargo nextest run --locked -p refugium-view -E 'binary(wizard_texts)'`: exit 0,
  `9 tests run: 9 passed, 0 skipped`.
- `bash ci/code-docs-check.sh`: exit 0, `code-docs check: ok (195 code files, 302
  docs files, 11 listed as code)`.
- `bash ci/run-decision-test.sh`: exit 0, `run-decision tests: 65 passed, 0 failed`.
- `cargo nextest run --locked --workspace --all-targets --no-fail-fast`: exit 0,
  `552 tests run: 552 passed (1 slow), 9 skipped`.
- Not run: `scripts/plan-gate-d23.sh` static (red on the base too; out of scope per
  the brief).
