# U10 physical readback

The selected public kit opens a separate **Check physical copies** session. Loading the reference starts the count at zero. Scanning a matching record credits one distinct value and identifies its kit row. Repeated scans leave the count unchanged. Missing rows remain listed. Unknown input is refused without echoing it. A new kit or readback session clears the checklist.

The scanner consumes keyboard events ending in Enter or Tab. The component has no paste or file-import action. It tracks positions in expected public strings without retaining the typed scan. Case and grouping are normalized for encoded public records. Case-sensitive public seat-key text stays case-sensitive. The checklist does not attest a particular physical medium or replace wallet verification.

The Nix GUI/view run passed both physical matcher regressions and the Slint keyboard-event test `create_6_9_behaviour::u10_physical_scanner_keeps_focus_and_counts_only_readback`. The GUI test minted a practice wallet, opened a recipient kit, and exercised a wrong record, trailing non-ASCII input, a complete key part, a duplicate, an extra Enter and reopening the kit. The keyboard events were simulated; no hardware scanner was exercised. [Test output](../../../.build/u10-suite.log)
