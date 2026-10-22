# walk-2 PR 1 build, STOP 1: `continue_after_synced_connect`'s Balance and Receive cases

Raised by the walk-2 PR 1 build implementer at S4b GREEN, on branch
`build/walk2-pr1` (draft PR #50). The head is `b1fadad`, RED(S4b). S4b's GREEN
code is written but not committed. It is in the worktree
`/scratch/code/shibboleth/rw-build-walk2-pr1` as uncommitted changes, and also
saved as `/scratch/code/shibboleth/rw-walk2-pr1-logs/s4b-green-wip.patch`
(255 lines; `git apply` on `b1fadad`).

## The point

Plan S4b, row `continue_after_synced_connect`, Expected says:

> Balance after the node was lost → Node screen → Retry, Synced → "Continue to
> Balance", focused; pressed: Balance's read runs (its calls follow); Receive
> alike with its read

Its Catches cell names "one that opens Balance without its read".

The spec does not allow this. §12.1 row E25 covers a Connect from the Node
screen or any Retry:

> once Synced, the open Restore step's own state (step 5 waits for Check), and
> §12.2's and §12.3's screens show §12.2's check-again text | … | steps 5 and
> 6's results cleared, as row E1: no kept results

The Retry that leads to "Continue to Balance" is such a Connect. It clears the
kept results. `BalanceModel::begin_read` then refuses, because
`restore.watch_stamp(node)` / `restore.kept(node)` is `None`. Balance shows the
check-again text, so no read can run. Receive is the same. §4.2.1's "opening
Balance or Receive reads, §12.2" names what the opener does. Under E25 that
opener's read is gated, and it makes no call.

The plan says the spec wins and the plan is the defect. This is not one of the
plan's listed open points. The STOP list covers it: a behaviour a row states
that differs from what the build gives means "the plan's derivation is then
wrong". So the row cannot be made to pass as written, and I have not loosened
it.

## Measured (uncommitted scratch runs, files restored afterwards)

- **S4b GREEN as built.** `continue_pressed` navigates, then calls
  `BalanceBridge.opened()`, `receive-opened()` or `send-opened()`. Pressing
  "Continue to Balance" opens Balance with Core calls `[]`. Its node-data text
  is `["Refugium needs this setup checked and watched again: press Check
  (Restore, step 5), then 'Watch this setup'."]`. Receive gives the same calls
  `[]` and the same text. Log: `rw-walk2-pr1-logs/s4b-measure.txt`.
- **The Catches mutant, with no opener called for Balance and Receive.** It
  gives identical calls `[]` and identical node-data text. So the mutant cannot
  be caught through calls or the shown text. Log:
  `rw-walk2-pr1-logs/s4b-measure-mutant.txt`.
- **The rest of the row passes on S4b GREEN:**
  - Create step 3, with its keys and names kept.
  - D24-E32 (1)'s held start-up try.
  - Send: no call.
  - The start screen.
  - Restore step 3, with the card kept.
  - In every case, focus on "Continue to …".
- **S4b's other rows pass on GREEN:** `node_screen_connected_line`,
  `connect_secondary_while_synced`, `synced_after_leaving_node_moves_no_focus`
  and `node_form_order` (log `s4b-g1.txt`).

## Options for the decider (no recommendation is binding)

- **A.** Keep the opener calls, as spec §4.2.1 says. Rewrite the row's Balance
  and Receive cases to assert what E25 gives: the place, the label, the focus,
  that pressing makes no Core call, and that the check-again text shows. Drop
  the "opens Balance without its read" Catches item, which no observable
  separates under E25. Possibly add a source read in its place, that
  `continue_pressed` calls the screens' openers.
- **B.** As A, but reach Balance after a Retry at the same port and cookie
  file, with the kept results surviving. That needs a spec change to E25, which
  is outside this build.
- **C.** Change the cases so that Balance is opened from the Node screen with
  the watch still kept. This is impossible, because every route to Synced from
  Node not reachable is a Connect (E25).

S4b's build mutants are not run yet. Its GREEN commit waits on this ruling.
