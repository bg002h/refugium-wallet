# walk-2 PR 1 build, STOP 1: ruling

Decider: Opus, under Brian's autonomy grant (2026-10-21). Input:
`design/agent-reports/walk2-pr1-stop-1.md` (head `d3c0148`). Read-only on spec,
plan and code; the S4b WIP in the worktree was not touched.

## 1. Ruling: option A, with a different replacement mutant

The plan is the defect. The spec gives the right result. §12.1 row E25 says a
Connect from the Node screen, or any Retry, clears steps 5 and 6's results. It
also says that once Synced, §12.2's and §12.3's screens show the check-again
text. §12.1's case table (step 1, "presses Connect again on the same node (or
Retry after a Core restart)") decides the same-node case on purpose. The holder lands on
Balance or Receive and is told exactly what to do: press Check (Restore, step 5),
then "Watch this setup". That fails closed. It gives no wrong amount, address or
binding, so no erratum is owed (option B rejected). Option C is impossible, as
the STOP says.

Keep the opener calls in `continue_pressed`, as the S4b WIP has them (§4.2.1:
"the screen it opens does what opening it does"). Do not add a source read for
them. In every state the spec reaches, Continue opens Balance and Receive only
after an E25 Connect. The opener's only effect there is its gate, so a source read
would pin the code's form, not a spec rule.

**Why the STOP's suggested mutant cannot stand in.** The row's Balance and
Receive cases lose the node through a read's reply (`lost_on_balance`,
`lost_on_receive`: `GetBlockchainInfo` NoReply). That is row E18, and it already
clears the kept results (`refugium-node` `node.rs` `finish_job`,
`results_epoch += 1`) before the Retry. So a mutant that drops E25's clear
(`node.rs` L540) also gives calls `[]` and the check-again text, and this row
cannot catch it. The mutant this row can catch is the place: the Balance case's
label and screen.

## 2. Replacement row text (plan S4b, `continue_after_synced_connect`)

**Expected.** Replace exactly this fragment:

> Balance after the node was lost → Node screen → Retry, Synced → "Continue to Balance", focused; pressed: Balance's read runs (its calls follow); Receive alike with its read;

with:

> Balance after the node was lost (a read's reply, §12.1 row E18) → Node screen → Retry, Synced → "Continue to Balance", focused; pressed: Balance, no Core call by the press or the opening (the Retry's Connect cleared the kept results, §12.1 row E25), and its node data the check-again text "Refugium needs this setup checked and watched again: press Check (Restore, step 5), then 'Watch this setup'."; Receive alike: "Continue to Receive", focused; pressed: Receive, no Core call, the check-again text;

**Catches.** Replace exactly this item:

> one that opens Balance without its read

with:

> a place that loses Balance (`continue_to` without its Balance arm gives "Continue to the start screen")

**Build mutants (S4b GREEN).** Replace:

> no `focus-continue` change on Synced, and
> Continue to Restore through `RestoreBridge.opened()`
> (`continue_after_synced_connect`, each alone)

with:

> no `focus-continue` change on Synced, Continue to Restore through
> `RestoreBridge.opened()`, and `AppView::continue_to` without its
> `Route::Balance` arm (`continue_after_synced_connect`, each alone)

The mutant: delete the line `Some(Route::Balance) => (Route::Balance, texts::CONTINUE_BALANCE),`
in `crates/refugium-view/src/app.rs` `continue_to`. Balance then falls to
`_ => (Route::Start, texts::CONTINUE_START)`. The row's
`focus_on(&app, "Continue to Balance", "Balance")` fails, because the focused
button is "Continue to the start screen", and so does the route assert after the
press. It still compiles, because the wildcard arm stays. The implementer runs it
at GREEN and quotes the failing line, as the plan's §3 preamble requires.

**Witness lines** (`design/PLAN_walk2_pr1-witnesses.tsv`). Replace line 49:

```
S4b	continue_after_synced_connect	one that opens Balance without its read	pressed: Balance's read runs (its calls follow)
```

with these two lines (tab-separated):

```
S4b	continue_after_synced_connect	a place that loses Balance	"Continue to Balance", focused; pressed: Balance, no Core call
S4b	continue_after_synced_connect	`AppView::continue_to` without its `Route::Balance` arm	"Continue to Balance", focused
```

The first line's mutant is a fragment of the new Catches item. The second line's
mutant is a fragment of the Build mutants text and of no Catches item, so it
counts toward the step's Build-mutant tally. Both states are fragments of the new
Expected. After the edit, run `scripts/plan-gate-walk2-pr1.sh` (part
"witnesses").

**Test-side consequence** (the implementer's, in S4b GREEN). In
`crates/mr-gui/tests/round_screens.rs`, `continue_after_synced_connect`: the
Balance and Receive cases assert `route`, the focused label, no new
`sc.calls()` after the press (pump as the Send case does), and that the node-data
text equals the check-again text. Drop the `add_balance_read` and
`add_receive_read` scripts from their `connect_synced` calls, and fix the comment
"Continue opens Balance with its read". This rewrites the RED row's assertions,
so the GREEN commit message says so and cites this ruling.

## 3. Spec text

None needed. E25 and §12.1's case table already decide the behaviour, and it
fails closed.

Optional, for the coordinator to file (deferred-minor, ownerless; not a gate):

```
- M (STOP 1 ruling, `design/agent-reports/walk2-pr1-stop-1-ruling.md`): §4.2.1 "Connected" says "(opening Balance or Receive reads, §12.2)", but every route by which "Continue to Balance" or "Continue to Receive" can open runs through a Connect (§12.1 row E25), so that read is always gated to the check-again text; the plan read the parenthesis as "the read runs". A clarifying clause, or a Continue that names Restore step 5 in that state, is Brian's to weigh at the next walk; fails closed.
```
