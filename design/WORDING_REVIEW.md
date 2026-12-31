# Taproot Send wording for review

From `SPEC_taproot_send` section 4. Device compatibility still awaits a physical trial.

| ID | Placement | Text |
|---|---|---|
| T1 | Receive, policy card | This is a taproot wallet. Every device that will ever sign for it, an heir's too, must be able to sign a taproot script. Their makers say these can: a Coldcard with the newest EDGE firmware, a Ledger with Bitcoin app 2.2.1 or later, a BitBox02 with firmware 9.21.0 or later, a Specter DIY with 1.9.0 or later, a Krux with 25.03.0 or later. A Jade cannot. For any other device it is not known. Put in a small sum first and send it out again with your devices, before more goes in. |
| T2 | Send and the sweeps, in place of a result | The size of a payment from this wallet could not be worked out, so no PSBT was built. |
| T2, when `mr` gave a message | the same, one line | The size of a payment from this wallet could not be worked out, so no PSBT was built. mr says: `<message>` |
| T3 | the greyed `-tr` presets | Not in this version: no signing device has been tried with a taproot wallet yet. |
| T4 | kit, date steps and rest steps | For `<w>` the device must be able to sign a taproot script. Take a Coldcard with the newest EDGE firmware: the steps below are for it. A Ledger, a BitBox02, a Specter DIY or a Krux, each with its newest firmware, can sign such a script too, but none of them can read the policy file of step 6. A Jade cannot sign it. |
