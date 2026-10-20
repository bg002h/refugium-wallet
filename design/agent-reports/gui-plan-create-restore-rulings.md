# GUI plan draft 9: Brian's PMD rulings folded (2026-10-19)

Author: Opus, medium effort, from the brief
`coordinator/briefs/gui-plan-create-restore-rulings.md`. Fold commit 373c36a on
`plan/ui-create-restore` (PR #21), from 183cd75.

## Per PMD

The plan's "D23 must-decides" section is now "D23 rulings (Brian 2026-10-19)"; each
entry states the decision only (the options and the author's recommendation are gone).
Every test Expected cell that read "as PMD-x rules" now states the ruled behaviour.

| PMD | Ruling | What changed in the plan |
|---|---|---|
| PMD-1 | recommendation (a) | entry rewritten; regtest rows unchanged |
| PMD-2 | recommendation (b) | entry; `create_step2_sibling_list` Expected inlined (no `sibling`/`sibling_keys` field, tick only, mr's refusal stands) |
| PMD-3 | recommendation (a) | entry; `create_print_button` Expected inlined |
| PMD-4 | recommendation (a) | entry; no test text changed (`send_save_binary` already matched) |
| PMD-5 | REPLACED: cookie file only | entry rewritten; tests below; spec §4.2.1; FOLLOWUPS |
| PMD-6 | recommendation (a) | entry; `round_entry_points` Expected inlined |
| PMD-7a..7s | each as recommended | entries; Expected inlined: `receive_descriptor_r` (7a, 7b), `default_cookie_paths` (7c, 7f), `create_step2_complete` (7d), `restore_blank_lines` (7e), `send_from_both_failing` (7g), `create_step3_key_normalisation` (7h), `create_step1_advanced_to_guided` (7i), `create_cleared_text_lifetime` (7j), `reply_r4_http_503` (7k), `watch_poll_replies` (7l), `checks_6_7_rerun` (7m), `watch_5b_progress` (7n), `balance_amounts_while_watching` (7o), `balance_no_amounts_during_rescan` (7p), `run_e24_r9_r10_no_run` Pins (7q); 7r's row already stated it |

Also: the status block, the "Who builds it" paragraph and the follow-up
reconciliation's PMD-7x key now say ruled; reconciliation row r1 send M-2 (check 1's
`rpcauth` wording) moved from Deferred to Closed (the ruling removes that clause),
test `check_1_cookie_unreadable`.

## Tests (PMD-5)

- Removed: `giveup_userpass_wrong_credentials` (D23-2, `reconnect.rs`).
- Added: `node_screen_cookie_signin_only` (D23-2, `node_screen.rs`): no other sign-in
  choice; no User name or Password field in the screen's element tree.
- Changed: `node_screen_fields` (Sign in with "Cookie file" shown, not editable; Cookie
  file path; no User name/Password); `check_1_cookie_unreadable` (text verbatim, names
  no other sign-in; Pins gain PMD-5); `round_screens_accessible_names` (Password clause
  and PMD-5 dropped).
- Counts unchanged: 266 tests, D23-2 55 (`plan-d23-coverage: ok: 266 tests, D23-0 7,
  D23-1 17, D23-2 55, D23-3 48, D23-4 23, D23-5 52, D23-6 25, D23-7 33, D23-8 6`).

## Spec lines changed (`design/SPEC_ui_refugium_wallet.md`, §4.2.1 only)

- L533 Node field "Sign in with": now `"Cookie file", shown, not editable: user name
  and password sign-in is not in this round (Brian 2026-10-19; FOLLOWUPS
  gui-rpc-user-password-signin)`. Reading taken: the row is kept as a non-editable
  value (like Address) rather than deleted, so §12.1 row E2's "Port, Sign in with, its
  fields" stays true without a further edit.
- Old L535 "User name, Password" row: deleted.
- L554 check 1 text: the clause ", or sign in with a user name and password from your
  node's `rpcauth` setting" deleted (advice lens: it named a path that no longer exists);
  the text now ends "Start Bitcoin Core with `-signet`."
- Old L628-630 Give-up: the sentence "With user name and password sign-in, a 401 after
  a restart ... until the give-up." deleted.
- Not changed: §4.2 "Finding the node", §10.1 and §4.6 sentences on the RPC password
  (plan-wide A1/U1, not this round); no journey row named the Password field.

Cite check (`python3 design/agent-reports/ui-spec-create-restore-cite-check.py`), last
line: `rpc misses: 0` (and `mr citations: 53, misses: 0`).

## FOLLOWUPS

- `gui-plan-d23-must-decide`: rulings recorded, status closed.
- New `gui-rpc-user-password-signin`: open; owning phase "a later GUI round, with U1
  secret handling"; Brian's quote.
- No PMD-7 item's owning phase moved (each stays in the D23 phase the reconciliation
  table names).

## Noted, not changed

- PMD-7c (Windows `%APPDATA%` first) differs from spec §4.2.1's listed order
  (`%LOCALAPPDATA%` first); this was the ruling's intent (FOLLOWUPS r1 send M-1) and
  the brief limits spec edits to PMD-5, so the spec text stays for UI spec draft 24.

## STOPs

None.
