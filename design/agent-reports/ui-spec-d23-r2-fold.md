# UI spec draft 23, review r2 fold: record

Author: Opus 5.5 (medium), 2026-10-19, per
`refugium-coordinator/coordinator/briefs/gui-ui-spec-d23-r2-fold.md`. Branch
`spec/ui-create-restore`, base f7d3012, fold commit 2e09651. Reviews folded:
`ui-spec-d23-r2-create.md` (0C/1I/3M/1N), `ui-spec-d23-r2-restore.md` (0C/2I/6M/0N),
`ui-spec-d23-r2-send.md` (0C/2I/4M/1N). Not re-reviewed.

## Per finding

| Finding | Fixed how | Deviation, and why |
|---|---|---|
| create I-1 (seed letter unexplained; wrong letter mints a wrong card) | §8.3 new paragraph "The seed's letter" after the step table: the reviewer's text (letter table as a fixture, heading `seedrun.rs:241`, 16 lines; hint; amber repeat on Minted of each stdout line beginning `seat ` and containing `typed, not checked against a seed`); journey row (warning) | Added: the field's refusal text "A seed's letter is one letter, A to P." (either case, stored upper case), so the implementer does not invent one; cited the 16 lines' source `mr_codec::seeds::block_table()` (`seeds.rs:1426`) and the two-space indent (`seedrun.rs:244`); noted mr prints such a line for every seat (run: 2 lines for `B,P` with presets `none` and `classic`), so the amber block always shows this round |
| restore I1 (Balance top line sums every output of N) | §12.2 Balance bullet 2 replaced with the reviewer's text (only outputs whose `parent_descs` hold one of this export's `descriptor`s; others in no amount; `getbalances` check line counts them); §12.1 journey row "made by something else" aligned | none |
| restore I2 (-18 after Core restart lands in Node error) | §4.2.1: the reviewer's -18 rule after the Node error paragraph; check 10's cell points to it; §12.1 journey row "restarts Bitcoin Core while Balance, Receive or Send is open" | Extended to §12.3, which the reviewer's rule names but gives no screen for: Send is disabled meanwhile, its fields keep what was typed, a PSBT not yet saved is dropped and built again (consistent with send I-2's gating; no new design choice beyond "disabled while N is not watching") |
| send I-1 (HTTP status vs RPC error) | §4.2.1: the reviewer's text after "Connect runs the checks …" (JSON-RPC 1.0; body read first and classified by `error.code`/`message` whatever the status), with the -18 rule added to the list; Node error parenthesis replaced with the reviewer's | Cite L41-58 (the function `JSONErrorReply` starts at L41; reviewer wrote L40-58); added the regtest measurements |
| send I-2 (Send not gated by check 10 / 5a) | §12.3 paragraph before Fields with the reviewer's text; §4.2.1 check 10 now reads "§12.2's and §12.3's screens" and "(§12.3: Send is disabled)"; §12.3 journey row | none |

## Core checks run (Bitcoin Core 31.1 via `ci/regtest/get-core.sh`, sha256 OK; dir removed)

Regtest, raw HTTP with the cookie:

- legacy (no `jsonrpc`) unknown method: HTTP 404, body `{"result":null,"error":{"code":-32601,"message":"Method not found"},"id":1}`; JSON-RPC 2.0: HTTP 200, same error in the body.
- legacy `getwalletinfo` on a wallet not loaded: HTTP 500, error -18 "Requested wallet does not exist or is not loaded"; 2.0: HTTP 200.
- `createwallet` (`disable_private_keys`, `blank`, `descriptors` true, `load_on_startup` false), `stop`, restart: `listwallets` `[]`, `getwalletinfo` on it HTTP 500 / -18; `loadwallet` then `getwalletinfo` HTTP 200.
- `-disablewallet`: legacy `listwallets` HTTP 404 / -32601.
- `help listunspent`: `parent_descs` present ("List of parent descriptors for the output script of this coin").
- -28 at warm-up was not caught (regtest started too fast); r1's record measured it via `bitcoin-cli`. Its HTTP status is from source.

Source at v31.1 (`/scratch/code/bitcoin`): `src/httprpc.cpp` L41-58 (`JSONErrorReply`: 500, 400 for -32600, 404 for -32601; "Sending HTTP errors is a legacy JSON-RPC behavior"), L164 (2.0 catches errors), L231/L234 (legacy path to `JSONErrorReply`); `src/rpc/protocol.h` L50 (-28), L80 (`RPC_WALLET_NOT_FOUND` -18).

## Other machine checks

- Cite check (`design/agent-reports/ui-spec-create-restore-cite-check.py`) at 2e09651: `mr citations: 50, misses: 0`, `rpc misses: 0` (new: `seedrun.rs:241`, `seedrun.rs:244`, `seeds.rs:1426`, `seating.rs:5909`, each printing the cited text).
- mr f8f8b786 (crates = 94757414), API spec §8.2's REC0/REC1, `owner-heir --preset none`, roles `creator:C`/`heir:P`, seat map `C,P`: exit 0, digest `5a2cfb48107bda91`; stdout has `seat map unverified`, then `seat 0: letter C typed, not checked against a seed (block `cactus` … `copper`): …`, `seat 1: letter P typed, …`, then the `seed letters …` heading and `  A: abandon … avocado` to `  P: useless … zoo`.

## Minors and Nits

Not fixed: FOLLOWUPS `ui-spec-d23-r2-deferred-minors` (status `deferred-minor`, owning
phase "GUI plan update (create/restore)"), one line each: create M-1..M-3, N-1;
restore M1..M6; send M-1..M-4, N-1.

## STOPs

None. Every fix used the reviewer's text or a direct consequence of it; no point needed randomness.

## Not covered

- -28 under legacy JSON-RPC not triggered live (source only).
- Core 26.0 to 30.x not run (the "JSON-RPC 1.0" rule is chosen so it holds on all of them; 2.0 exists from 28.0).
- Restore I1's `parent_descs` filter not re-run here (the r2 restore reviewer measured `parent_descs` ending in the export's checksums on 31.1).
- The reviewers' design concerns (mr kit-note lines naming `--seeds` on argv; wallet N accumulating stale descriptors; `wsh` fee sizing by the largest satisfaction) are ungraded and not folded.
- No re-review of this fold.
