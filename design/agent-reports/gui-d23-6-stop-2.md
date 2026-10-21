# GUI D23-6 STOP 2: does Receive's earlier address come back once Balance shows amounts again?

Raised by the D23-6 implementer (Opus). A point §12.2 leaves undecided that the
Receive model needs; found by the phase's mutation pass (a Receive that keeps its
address across runs survived every planned row).

## Question

Receive was at Address ready (address A, read while the latest run had reached
Watching). Then Balance stopped showing amounts (for example a new run started by
Check and "Watch this setup", rows E5, E12; or a Connect, row E25, then Check,
"Watch this setup" and a run to Watching), and later Balance shows amounts again
(a Balance read after the new run reached Watching). No Receive read has run
since. Does Receive show A again, or no address until its next read?

## Where the spec is silent or pulls two ways

§12.2 Receive: "It shows an address only while Balance shows amounts, and
Balance's text in its place otherwise." and "The address stays on screen until
the next Receive read; the screen says "Shown until a payment to it arrives. …"".
Read together and literally, A comes back as soon as Balance shows amounts again.

§12.2 "Reads": "No amount read before the latest run reached Watching is ever
shown: a read counts only when it was made after it (an import or rescan that
ended moments before may have found more than an earlier read saw)." That rule
names amounts only. A's "unused" finding (item 2: `getreceivedbyaddress` 0) was
read before the new run reached Watching; after a Connect to another node or
datadir (E25) it was read on a different node altogether.

`receive_same_until_payment` pins "stays until the next Receive read" while
Balance keeps showing amounts; `receive_shown_only_when` (plan review r3 tests
I-1 fix text) pins that A is not shown while Balance shows no amounts. Neither
reaches the moment Balance shows amounts again.

## Options

- **A.** An address is shown only when its Receive read was made after the latest
  run reached Watching (the amounts rule applied to the address): after a new
  Watching, Receive shows no address until opening Receive or its Refresh reads
  again (in the app, opening Receive always reads, so the screen is empty only
  while that read runs).
- **B.** The literal reading: A comes back as soon as Balance shows amounts again,
  until the next Receive read.

## Recommendation

A: it fails safe (no address whose "unused" was read before an import or rescan,
or on another node, is handed out as current), and in the app it costs nothing
visible, since opening Receive reads. A spec sentence would say: "An address read
before the latest run reached Watching is not shown."

## Provisional build (replaced by the ruling)

A. `refugium_view::balance::BalanceModel::receive` shows a Receive read's result
only while its watch stamp (the run, the node's results epoch and the inputs'
generation) equals the current one; otherwise Receive shows no address
(`ReceiveState::Waiting`) until its next read. Added row
`stop_2_address_not_kept_across_runs` (`crates/refugium-view/tests/receive.rs`).
Every other row continues.
