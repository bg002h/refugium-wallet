# GUI D23-6 STOP 1: Address ready after "Checked, not every seat tied" cannot happen at mr 922027fe

Raised by the D23-6 implementer (Opus). The row `receive_not_tied_repeats_line`
(RCV-5, MD23-10) expects a value the build contradicts: mr refuses the address.

## Question

§12.2 says Address ready's amber block "also repeats verify's last line" after a
step 5 state of "Checked, not every seat tied". With the mr the GUI is pinned to,
can a Receive read reach Address ready from that state, and what does the row pin?

## Where the spec and the build disagree

§12.2, Address ready: "After a step 5 state of "Checked, not every seat tied",
the amber block also repeats verify's last line." MD23-10 (a): "Allow watching,
amber, and repeat the line beside Receive [§12.1, §12.2]".

Plan row `receive_not_tied_repeats_line`: "after S5-2 the amber block repeats
verify's last line".

mr 922027fe's `api::address` refuses every seat that `api::verify` calls only
filled, with code 1, before it derives an address. Run on the restore set
(signet, tip 324,700 / 1,790,985,704, `@0=PLATE0`, `@1=PLATE1`):

| Seat checks given | `api::verify` | `api::address` (epoch 0, slot 0, index 0) |
|---|---|---|
| none | code 0, last line "verify: passed, but seats @0, @1 are only filled: …" (S5-2) | code 1, "mr: seat @0: filled by plate 1, but nothing on this card ties this key to this wallet: give the `--seat-check` value …" |
| `SC1` only | code 0, "verify: passed, but seat @0 is only filled: …" (S5-2) | code 1, "mr: seat @0: filled by plate 1, but nothing …" |
| `SC0` only | code 0, "verify: passed, but seat @1 is only filled: …" (S5-2) | code 1, "mr: seat @1: filled by plate 2, but nothing …" |
| `SC0`, `SC1` | code 0, "verify: passed" (S5-1) | code 0, `tb1qpa9tgjmjwlauwrnny0c5g5am9xgxmcznk4pgyx5pav2gavml3tlstfsw2n` |

So after S5-2 a Receive read ends in §4.1.1's refusal state for `api::address`
(§12.2 item 4: "code 1 or 2, §4.1.1's states and no address"): mr's failure
line first, then the panel, and no address. The repeated line never shows.
It fails closed: no address is handed out, and mr's own text tells the holder
to give the seat check (the panel's legend names step 4's field).

## Options

- **A.** The row keeps the spec's rule on a constructed `api::address`
  outcome (code 0, an address) after a real S5-2 Check, so the model's
  repeat is pinned as written; and adds a case on the real mr pinning what a
  holder meets: S5-2, then Receive gives the refusal state with mr's line and
  no address. The spec thread notes in §12.2 that at 922027fe an untied seat
  makes `api::address` refuse, so the repeated line shows only with a future
  mr that hands out an address for a filled seat.
- **B.** The row pins only the real behaviour (refusal state after S5-2); the
  repeated line is removed from the spec and the model.
- **C.** Hold the row until mr decides whether `address` should hand out an
  address for a filled seat (a cross-repo ask), the row failing meanwhile.

## Recommendation

A: the model follows the spec's text, which stays right if mr later allows the
address, and the row also pins the outcome a holder actually gets now (a
refusal, fail-closed). Spec text only; no behaviour changes.

## Provisional build (replaced by the ruling)

A, in `crates/refugium-view/tests/receive.rs` `receive_not_tied_repeats_line`:
case (a) the real mr after S5-2 gives `ReceiveState::Refused(Refused)` with
mr's failure line and no address; case (b) a constructed code-0 outcome after
the same real S5-2 Check gives Address ready with the amber block
[mr's trailer line, the no-signer line, verify's last line]; case (c) after
S5-1 (tied) the block has no third line. The model (`refugium_view::balance`)
repeats the kept results' verify last line on Address ready when their Check
was S5-2. Every other row continues.
