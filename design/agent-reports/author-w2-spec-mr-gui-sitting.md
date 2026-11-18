**⚠ Claude Opus 5.5 (claude-opus-5-5). Important findings: the Creator's emergency key cannot be planned under W1's ST-PLAN-19 without a workaround (STOP-5); note §2.2's spawn environment cannot open a windowed terminal (STOP-8, B45 raise); W-walk-22's spend branch has no hot wallet to land in (STOP-4).**

# Report: W2 spec author (mr-gui side of the sitting)

Author: Claude Opus 5.5 (claude-opus-5-5), agent type implementer, effort medium. Date 2026-11-17.
Brief: coordinator `briefs/author-w2-spec-mr-gui-sitting.md`. Worktree `/scratch/cache/wt-rw-w2-spec`,
branch `spec/w2-mr-gui-sitting` from rw origin/main b4cd8744; mr read at 5c4f5966.

## Progress log (appended as I go)

- Worktree created at b4cd8744.
- Read: note §1-§2.16, §3-§5 (mr 5c4f5966); W1 spec §1-§14.4, §19-§23; W1 author report walk/AW rows;
  architect items 1-16; rulings B1-B52, M1-M17, walk rows 1-22; memories (7). Phase 0 (`--root-record`,
  `mr_codec::sitting::{text,handback}`) is BUILT at mr 5c4f5966; `plan.rs`, `closing.rs`, `crates/mr-sitting`
  are NOT (W1 build items 1, 4-11 outstanding).
- Read rw: S4-7/S4-8, S5-0..S5-6, S6-1/S6-3, UI §4.6.3/§4.6.4/§8.3 heads, D15, sitting module/feature/CI,
  create run/request/seat_path, draft schema, Receive. Facts: Create is signet-only (`run::NETWORK`);
  Build my own has no phone wallet and mr-gui has no hot wallet today; mint goes through `api::create`
  (CreateRequest has `root_record` at mr 5c4f5966); rw pins mr-codec 3815bb4e (no `sitting` module).
- Next: write spec, gate, run gate RED/GREEN.
- Spec + gate committed 64a3ae0 (spec, `scripts/spec-gate-w2.sh`, scripts/README row, FOLLOWUPS
  `w2-m-c9-duration`). Errata live in the spec (§W2-25), same commit.

## Where each source item is decided (spec section)

Design note: §1.5 W2 stub -> whole spec (scope §W2-0); I1 -> §W2-5, §W2-12; I2 -> §W2-7, §W2-9;
I5 -> §W2-6 (sitting folder = USB drive); I6 -> §W2-6, §W2-10 action 1; §2.3 -> §W2-6 (`sit`),
§W2-10 (`verify`); §2.10 -> §W2-9 (`root_record`, keys, seat map, roles); §2.11 -> §W2-5;
§2.12 -> §W2-7 (refusals 3-4, Q8); §3 O3 -> §W2-16 (none: B51); O5 -> E-W2-1.
W1 spec: §4.2 grammar -> §W2-5/§W2-12 (F1); §5 -> §W2-7 (F2); §7 I8/I9 -> §W2-12 (F3/F4);
§12.4 verify code -> §W2-10; §14 `--root-record` -> §W2-9; STOP-3 (a) -> §W2-12 hot-only plan;
STOP-4 -> §W2-10 (code typed in mr-gui, holder's word); STOP-11/B51 -> §W2-16 (no passphrase
choice in mr-gui).
W1 author report rows marked W2's: AW 4 -> §W2-12 (floor none: first card, no history input);
AW 11 -> §W2-12 (`first_hot_child` always given with `hot`); W-walk-3/4/6/7/16/18/19/20/22 below.
Architect items 1-16: 1 -> §W2-10 (code); 2 -> §W2-10 action 1 ("Check this plate" spawns
verify); 3 -> §W2-11; 4 -> §W2-12; 5 -> W1's (mr-gui never writes an unused `letters none`
root: §W2-3 mask = grown letters); 6, 7, 9, 10 -> W1 only; 8 -> §W2-12 (`hot ?`,
`hot-floor-by-letter`); 11 -> §W2-12; 12 -> §W2-16 (O3 moot under B51); 13 -> E-W2-1; 14 ->
§W2-12 (no `hot-seat`); 15 -> §W2-12 (floor 15 unreachable on a first card); 16 -> §W2-12
closing check.
Brief open points: RS C3 -> STOP-10; C4 -> §W2-16 (S4 order stands); C6 -> §W2-16 (depth 1);
C9 -> FOLLOWUPS `w2-m-c9-duration`; Linux terminal fallback -> §W2-6; [O3] -> §W2-16.

## Walk rows owned by W2

- W-walk-3 ("0 or 1 now"): §W2-12 W2-H-01 (No default / Yes), W2-H-02 (path, more later, names
  the parent seed).
- W-walk-4: §W2-12 "Whose" / "From which seed" lists (STOP-11 for the emergency key).
- W-walk-6: §W2-5 export refusal 2 (W2-X-02, naming the seed).
- W-walk-7: §W2-2 item 3, W2-S-04; Co-signer default drawn; `accept_grown_cosigner` (§W2-9).
- W-walk-16: §W2-10 Receive, W2-V-07.
- W-walk-18: §W2-11 (action stays on steps 5/6, after reopen).
- W-walk-19: §W2-4, W2-PC-01/02 (STOP-6 for the public count).
- W-walk-20: §W2-10 action 3, W2-V-04/05/06, state "checked by its holder's word".
- W-walk-22 (W2 half): §W2-13 (STOP-4).

## Machine checks (gate output, pasted)

GREEN on the committed spec:
`spec-gate-w2: cites 53, quotes 22, symbols 27, file keys and flags 62, texts 59, trace rows 40, stops 12, build impact 15; 0 failure(s)`

RED once, planted bad cite (`create/run.rs@b4cd8744:L17` -> `L1700`, a copy in the scratchpad), rc=1:
`FAIL cite crates/refugium-view/src/create/run.rs@b4cd8744:L1700: lines 1700-1700 outside the file (374 lines)`
`FAIL symbol K7: 'pub const NETWORK: Network = Network::Signet;' not in crates/refugium-view/src/create/run.rs@b4cd8744:L1700`

`--self-test` (one fault per check, all caught): cite, quote, symbol, I1 key, create flag, text id,
TRACE expected cell, STOP numbering, Build impact numbering, fixture plan-id ->
`spec-gate-w2 self-test: every planted fault caught`.

What the gate does NOT cover: whether texts read well or are right; whether any TRACE row is
achievable (no `mr-sitting`, no `plan::write` at mr 5c4f5966); that the §W2-9/§W2-12 requests
mint; `x-terminal-emulator -e` behaviour; K16's parentage words beyond the cited line; coordinator
status cites; completeness of §W2-26's test list (the plan's RED run decides it).

## Rulings and walk rows vs shipped spec text

One line per B1-B52, M1-M17 and W-walk-1..22 is spec §W2-27. Rows that affect shipped rw text, each
with its erratum in the same commit: B3 -> E-W2-3 (UI §8.3), E-W2-4 (S5-0, S5-2); B5 -> E-W2-6
(S4R); B13 -> E-W2-2 (UI §4.6.3 item 3; the S4 half already S5-E4); M8/B44 -> E-W2-1 (UI D15);
M12 -> E-W2-8 (UI §4.6.4); the stage-with-roots letter rule -> E-W2-7 (S5-4); schema 2 -> E-W2-5
(save/load D-5). Every other ruling and walk row: "no spec text affected".

## STOPs (spec §W2-24; spec written to each recommendation)

- STOP-1: keep a "made elsewhere, key record" route beside the sitting? rec keep (a).
- STOP-2: roots: at most one, root 1, the Creator's? rec yes.
- STOP-3: "How it is made" defaults (Creator, emergency, Heir grown; Co-signer drawn per W-walk-7)? rec as written.
- STOP-4: W-walk-22 "spend from this computer" has no mr-gui hot wallet: rec show disabled, file hot wallet as own item.
- STOP-5 (Important): step-2 names are encrypted-file-only but I1/I2 are public; and the emergency key breaks W1 ST-PLAN-19: rec I1 person = role token, emergency `<token>-emergency`.
- STOP-6: W-walk-19 public plate count unknown before Mint: rec seed plates exact, public at step 6.
- STOP-7: phone wallet plate default: rec on.
- STOP-8 (Important, B45 raise against note §2.2): terminal needs DISPLAY/WAYLAND_DISPLAY/XAUTHORITY: rec give them to the terminal only, mr-sitting under `env -i` with the note's four.
- STOP-9: B44 fallback also offers "make the card without a phone wallet": rec yes.
- STOP-10: RS C3 taproot in Build my own: rec unchanged (not offered).
- STOP-11: phone wallet holders/parents (emergency key allowed as parent?): rec Creator and Co-signers, emergency key allowed.
- STOP-12: all §W2-17 texts drafted, unapproved; decision-like ones listed.

## Fable consult requests

FABLE CONSULT REQUEST: Is the §W2-6 spawn (terminal gets PATH, LANG, XDG_RUNTIME_DIR, DISPLAY,
WAYLAND_DISPLAY, XAUTHORITY; `/bin/sh -c 'exec env -i PATH=… TERM=… LANG=… XDG_RUNTIME_DIR=…
mr-sitting sit --plan "$1" --hand-back "$2"' sh <plan> <hand-back>`) an adequate realisation of
note §2.2's "emptied environment … no LD_PRELOAD" intent, and does `x-terminal-emulator` (a Debian
alternative the stick's W3 image chooses) open any channel (a terminal server such as
gnome-terminal-server, a session bus) through which mr-sitting's screen or input could leak
beyond what the note's §2.2 analysis covers? Settled: note §2.2 and B35 (TUI form), M13 (Linux
only), W3 chooses the stick's terminal. Files: rw design/SPEC_w2_mr_gui_sitting.md §W2-6 and
STOP-8; mr design/DESIGN_refugium_os.md L194-221.

## Not covered by this spec

mr-gui's hot wallet (STOP-4); watching the phone wallet's balance (Build impact 14); the
dashboard plane grid; W3/W6; the coordinator scripts catalog row for `spec-gate-w2.sh` (another
repo: the controller adds it, row text = the scripts/README row).

Counts: 0 Critical, 2 Important (STOP-5, STOP-8), 10 other STOPs, 1 Fable request, 40 TRACE rows, 15 Build impact items, 8 errata; commits: spec 64a3ae0, report (this commit).
