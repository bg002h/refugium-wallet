# Blind holder recovery

The automatic MD1/MK1 seating command failed on the issued kit. The separate minimal namespace replay measured exit 2 from `md descriptor --from-mk1`. An alternate reconstruction using the kit’s printed slot labels recovered both funded outputs in one Bitcoin Core regtest spend. The coordinator confirmed the spend and reported that Core refused both single-holder attempts.

## Inputs and reconstruction

The recovery program reads the keyless policy card, the three slot-labelled public key cards and the two authorized seed cards. The holder instructions specify P2WSH 2-of-3 sorted multisig, an empty BIP39 passphrase, the test-chain BIP48 account and a discovery gap of 20. I prepared the recovery code using those instructions and the shipped CLI help. The coordinator executed it in the isolated recovery environment. I did not inspect the creator wallet, its notes or its private files.

The program tries `md descriptor --from-mk1` first. After the observed failure, I added a second route. `md decode` supplies the template. `mk decode` supplies each key's account path, fingerprint and xpub. `md descriptor --template` accepts the three origin-notated keys at their labelled slots and emits the receive and change descriptors. For each of the two signers, the recovery program matches the MS1-derived account's entire chain code and compressed public key to the MK1 card.

A direct `mnemonic convert --from ms1=- --to xpub` attempt failed. On the public all-zero 128-bit entropy fixture, both that conversion and the direct conversion to WIF returned exit 2 with the “one-way derivation barrier” diagnostic. Decoding the MS1 card with `ms decode` and feeding the resulting phrase to `mnemonic convert --from phrase=-` succeeded for the same account xpub and child WIF targets. The program uses that route, passing private inputs through standard input.

## Spend check

Core scans both restored descriptors in 20-index blocks and gets each funded witness script and key path from a PSBT. The program derives only the child private keys needed for the discovered outputs. Each holder signs the same transaction independently. The strengthened assertions decode each input witness, count one signature per holder, compare the final pair of signatures byte-for-byte with the two individual signatures and require Core to accept the completed transaction before broadcasting it.

This covers the two supplied signers and both funded outputs on regtest. It depends on the supplied slot labels and English, unpassphrased seed cards. Discovery uses the current UTXO set, so this run cannot establish completeness for spent address history or for outputs beyond an empty 20-index block. The default card-seating failure remains a separate result.

## Observed results from the isolated run

The coordinator reported the hardened run mined transaction `6a7993418840861a2f38e4b9a38000ac895a9eff46d19d62032847a55bf1b113`. The funded outputs were on receive branch 0 at index 2 and change branch 1 at index 3.

| Signing material | Signatures on receive / change inputs | Core marked complete | Mempool acceptance |
|---|---|---|---|
| Holder 0 alone | 1 / 1 | False | Rejected |
| Holder 1 alone | 1 / 1 | False | Rejected |
| Both holders | 2 / 2 | True | Accepted, then mined |

Both single-holder attempts returned `mempool-script-verify-flag-failed` with “signature must be zero for failed CHECK(MULTI)SIG operation.” On each input, both final witness signatures exactly matched the two distinct signatures observed in the individual signing attempts. The private `spend.json` receipt records the two consumed outpoints.
