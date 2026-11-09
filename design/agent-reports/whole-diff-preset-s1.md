# Whole-diff review: rw#87 Preset multi-role, slice 1 (design/threat + executed advice)

Target: /scratch/cache/build-preset @ 5d76114, diff 341bdd22..5d76114.
Note: brief names build-preset-g6.md / g6b.md in the target; they live only in the coordinator repo (coordinator/agent-reports/). Read from there.

## Findings (appended as found)

### Probes run (refugium-view public API, real `api::create` on signet, scratch copy of 5d76114)

Scratch copy `/scratch/cache/whole-diff-preset/s1/src` (git archive 5d76114), three tests appended to
`crates/refugium-view/tests/create_round.rs` (`s1_probe_creator_and_cosigner`, `s1_probe_cosigner_and_heir`,
`s1_probe_untick_retick`), run `cargo nextest run --locked -p refugium-view --test create_round s1_probe --no-capture`
(3 passed; output `/scratch/cache/whole-diff-preset/s1/probe1.txt`). Observed, each as the spec says:
- Creator + Co-signer (Alice B / M, 2of3-heir): bar and card notice item 5 "Alice is the Creator, who holds no other
  role: untick their other roles."; PT-2 hints both ways; no WT-HEIR. Following item 5 literally (untick Co-signer)
  gives gate on, `creator=creator:B`, and a real Mint gives "Alice's kit" (one kit). Creator + Heir with two Keys:
  item 5, no WT-HEIR on any row (item 9 passes over it).
- Co-signer + Heir (Bob N / G on 3of5-2heirs, heir card kept by Carol, Co-signer + Executor): request
  `cosigner1=cosigner:N`, `cosigner1=heir:G`, `cosigner2=cosigner:O`, `cosigner2=helper`, `heir2=heir:P`,
  `cosigner1=executor:cosigner2`; item 4 "... one kit per role: 6 kits."; item 3 "Bob's card: kept by Carol";
  pills name each row once. Real Mint: "Bob's kit (Co-signer)" holds seed N only, "Bob's kit (Heir)" holds G and the
  no-card line "...in Carol's kit (Executor).", "Carol's kit (Co-signer)", "Carol's kit (Executor)". Co-signer N,M
  passes; N,M,F refused with WT-HEIR naming Key 2, 3, 4 of 5 under the Co-signer set (bar text identical).
- Untick / re-tick (Example, keys entered, mode Open): untick Heir clears G's seat and its key (cleared text), keeps
  M's key; gate "Choose the seed for Heir."; re-tick gives an empty Heir set, PT-4 "Tick the seeds Bob keeps as Heir,
  or untick Heir." (both remedies reach a passing gate), mode still Open; re-tick G, choose seat, real Mint gives
  the four PM-01 kits. Untick Co-signer: Bob becomes `heir1`, Carol stays `cosigner2`, real Mint gives "Bob's kit".
  Preset change to owner-heir: Co-signer unticked, Carol "Pick a role for Carol.", and back to 2of3-heir restores
  nothing (as specified).
No wrong card, letter, seat binding or instruction found in these runs.

### Build choice (a): G7's dropped 360 px leg and cursor source check

- Cursor: `pm_step2_multi_role_on_screen` reads `TickBox`'s `mouse-cursor: root.enabled ? pointer : not-allowed;` from
  source, and separately checks `accessible_enabled() == Some(false)` on the drawn Co-signer box and on Bob's Heir M
  (`accessible-enabled: root.enabled` is the same property the cursor reads). Together they cover the spec's
  not-allowed cursor on both disabled kinds (role box, letter). Nothing the spec requires is left unchecked here.
- 360 px: the dropped leg tested OP-14's pill wrap; pills are gone (PE-2), and PM-1 asks the boxes to be drawn as Build
  my own's, a one-line `HorizontalLayout` that does not wrap. Probe `s1_probe_checkboxes_at_360` (appended to the
  scratch copy's `crates/mr-gui/tests/create_round_behaviour.rs`, run `cargo nextest run --locked -p mr-gui --test
  create_round_behaviour s1_probe --no-capture`, output `/scratch/cache/whole-diff-preset/s1/probe2.txt`): at 360 px the
  Preset card is x 20..340, inner edge 324; Executor's box ends at 265.667 + 58.333 = 324.0 (Build my own the same).
  The boxes fit today with 0 px slack, and no leg checks the fit any more (Minor M1).

### Build choice (b): PM-08 leg-2 shape (build-preset-g6b.md)

Adding Dan as the second Heir on seat G is the minimal change that makes "Heir unticked on Bob" mintable on
3of5-2heirs; Bob is then Executor only (one kit, token `helper1`), Carol's mode still names him, and the leg asserts
"The card and this heir's key plates are in Bob's kit." against a real Mint. With leg 1 ("(Executor)" at two kits) it
pins both branches of `count_of(t) > 1` for the no-card line, which is what the spec row and the plan's catch line
ask. Gap: neither leg asserts that a card titled exactly "Bob's kit" / "Bob's kit (Executor)" exists, so the plan's
"a no-card line naming a kit title no card has" is checked only by text agreement with KIT_TITLE (Minor M3).

## Findings

Critical: none. Important: none.

Minor
- M1 crates/mr-gui/tests/create_round_behaviour.rs (create_step2_rows_on_screen, the removed 360 px leg): the four role checkboxes fit the 360 px card with 0 px slack (Executor right edge 324.0 = inner edge) and no leg now checks it; add a within-card-padding assertion at 360 px for the Preset row's four boxes.
- M2 crates/mr-gui/tests/create_round_behaviour.rs:3108 `if b.invoke_open_step(2) && sc.made_jobs().is_empty()`: the disabled-M click leg is skipped silently when the guard is false; make the guard an assertion.
- M3 crates/refugium-view/tests/create_round.rs:6366-6388 (pm_kit_titles_and_notes PM-08 legs): assert Bob's card title ("Bob's kit (Executor)", then "Bob's kit") beside Carol's no-card line, so the line names a title a card has.

Nit
- N1 crates/refugium-view/src/create/mod.rs:2641, 2267: item 5 on an unnamed Creator row reads "Creator is the Creator, who holds no other role: ..." and PT-2 "Seed B is already in Creator's kit (Creator)" (probe output); specified fallback title, refused rows only; for the wording review.
- N2 brief: build-preset-g6.md and build-preset-g6b.md are not in the target's design/agent-reports/; they exist only in coord:coordinator/agent-reports/.

Re-review: not a re-review (first round on this diff); 0 findings trace to a previous round's fix commit.

C / I / M / N: 0 / 0 / 3 / 2
