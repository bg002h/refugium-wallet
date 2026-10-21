# GUI D23-8 r1 fold (whole-diff r1 I-1; fold STOP 1 ruled B)

Fold commit ddb00b3 on `build/d23-8` (PR 38). It sits on top of 35cf21f, the
STOP 1 report, which this push also carries. No new STOP.

## Rulings applied

- **Whole-diff r1 I-1:** the status bar lacked Node not reachable's text and
  Retry. Brian ruled fix (a).
- **Fold STOP 1** (`gui-d23-8-fold-stop-1.md`): Brian ruled **B** on 2026-10-21.
  His reason: the state's own text tells the holder how to fix the problem.
  - The status bar shows the state's text and "Retry" whenever
    `NodeState::shows_retry` holds, that is in every state but Synced and Not
    connected.
  - This applies the STOP report's B switch exactly.

## What changed

- **`crates/mr-gui/ui/shell.slint`**
  - `Footer` takes a new property `round`. All seven round-screen footers set
    `round: true`.
  - When `root.round && NodeBridge.show-retry` holds, `Footer` shows the
    state's wrapping text with Retry under it. The running job's line sits
    beside Retry.
  - Retry is enabled exactly when `NodeBridge.can-connect` holds, and it runs
    `NodeBridge.connect()`.
  - The block's min-height is `state-text.preferred-height + 6px +
    Theme.min-target`, so the bar grows rather than clips. Both halves of the
    earlier fold agent's clipping fix are kept: Retry under the text, and this
    min-height.
- **`NodeBridge.not-reachable`** is not added. The earlier agent's uncommitted
  property and its setter were dropped because nothing else reads them.
  `ui/round/node.slint` and `src/node_screen.rs` are unchanged against
  452d3c6.
- **`crates/mr-gui/tests/round_screens.rs`**
  - New helpers: `status_bar`, `bar_texts`, `bar_retry` and `bar_clipped`.
  - New module-level alias `type Open = fn(&AppWindow)`. It clears clippy's
    `type_complexity` lint in both rows.
  - Comments cite STOPs by ID, not by report path.
- **`design/FOLLOWUPS.md`**
  - `gui-d23-8-provisional-stops`: a new line records fold STOP 1 as ruled B
    by Brian, with its rows.
  - New entry `gui-d23-8-fold-stop-1-spec-text`: spec tier, owner the spec
    thread, status open, owning phase "the next UI spec erratum or draft". It
    copies the form of `gui-d23-3-stop-5-spec-text`. It asks §4.2.1 to say
    that every state showing "Retry" shows its text and "Retry" on the status
    bar.
  - `gui-d23-8-whole-diff-deferred-minors`: its I-1 note now points to the B
    ruling.

## Rows

- **`fold_i1_status_bar_not_reachable_text_and_retry`** (the earlier agent's
  row, unchanged except its comment). It covers:
  - Not connected and Synced: the state's name only.
  - Node not reachable on the Node screen, the start screen, Restore and
    Create step 4: the name, the text once and one Retry, unclipped at 1440 px
    and 360 px.
  - Retry is disabled while Port is empty.
  - Retry from Create step 4 runs a Connect and keeps Create's inputs. Retry
    on Balance keeps Balance open.
  - It was RED on 452d3c6 for the right reason (the earlier agent's run).
- **`fold_i1_status_bar_every_retry_state_text_and_retry`** (new). It covers:
  - Wrong network on the Node screen and the start screen: the name, the
    text once and one enabled Retry, unclipped. The bar's Retry runs a Connect
    and the start screen stays open. After that the state is Synced, with no
    Retry and no text on the bar.
  - Node too old, Syncing, Tip old, Wallets disabled, Pruned and Node error:
    the name, the text once and one enabled Retry, unclipped at 1440 px and
    360 px. Node error's case uses a 399-character Core message.
  - RED against option A: it failed with "Node: the text in [\"Wrong
    network\", …] left: 0 right: 1". It is GREEN after the switch.

## Longest state text

The brief assumed Node not reachable's text is the longest. It is not:

| Text | Length |
| --- | --- |
| Node not reachable, U2 (the brief's example) | 183 characters |
| Pruned (`PRUNED_TEXT`, holds a line break) | 245 characters |
| Node not reachable, U1 (with a typical cookie path) | about 288 characters |
| Node error | no limit: it repeats Core's message verbatim |

Because the text wraps and the bar grows, length cannot clip Retry. The new
row checks the cases that stress this most: Pruned and a long Node error, at
360 px.

## Mutation evidence

The earlier fold agent ran 9 mutants against the option A row. All 9 were
killed; the logs are in `/scratch/code/shibboleth/rw-d23-8-logs/fold/mut/`:

- `always-enabled`
- `bar-clips`
- `drop-retry`
- `enable-not-job-running`
- `name-not-text`
- `no-job-line`
- `retry-does-nothing`
- `retry-navigates-to-node`
- `every-state`

`every-state` applies only to option A and is dropped under B. Its B
counterpart, the bar shown in Node not reachable only, is the new row's RED
above.

## Gate

The gate ran on ddb00b3's tree, before the commit. Logs are in
`/scratch/code/shibboleth/rw-d23-8-logs/fold-b/gate/` and the script is
`fold-b/gate.sh`, which is the phase-close gate with the STOP and fold rows
added to `added-rows`. Every job exited 0:

```
fmt, nextest (502 run: 502 passed, 5 skipped), doc, clippy, clippy-win,
deny, codec, codec-self, unwrap, xvfb (5 run: 5 passed),
regtest Core 310100 13 of 13, Core 260000 2 of 2, regtest-clippy, tree, toml,
rows (plan D23-8: 6 run, 6 passed), rows-xvfb (1 of 1),
added-rows (7 run: 7 passed: round_fields_take_seed_rule, mr_panel_widget_lines,
three stop_1_* rows, both fold_i1_* rows)
```

- **Earlier runs:** two gate runs before this one went red and were not
  used. The first failed on rustfmt layout in my new row. The second failed
  clippy `type_complexity` on `[(&str, fn(&AppWindow), Route); 2]`; the fix
  was the `Open` alias.
- **Checks the brief named that are not in this worktree:**
  - `ci/repro/vendor-freshness.sh`, `scripts/trace-quote-check.py` and
    `ci/code-docs-check.sh` do not exist in this repo, so they were not run.
  - Older test and source comments here do cite report paths, so no CI check
    flags them. The new text cites STOPs by ID anyway.
- **PR-CI only:** the `windows` and `g13` jobs run only on PR CI. I did not
  wait for them.
