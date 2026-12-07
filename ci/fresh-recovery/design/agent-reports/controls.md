# Public-fixture contract checks and drill review

On December 5, five controls passed and three contract checks failed. Rerun with `python3 contract_checks.py` from the drill directory. Exit 1 means at least one case failed. The script accepts the same MD, MK and MNEMONIC executable overrides as the chain drill and needs Linux bubblewrap.

| Case | Observed result |
| --- | --- |
| BIP84 seed-only restore | The zero-entropy BIP39 vector produced its published first testnet address. |
| BIP84 watch-only verify-bundle | The derived public-only bundle returned `result=ok`. |
| Address option on those two routes | Both returned 0 with the correct public address supplied. Each produced byte-identical stdout and stderr to its successful unconstrained baseline. Neither gave the documented multisig-only option a usage refusal. |
| Matching md comparison | The seated public card emitted to stdout equaled the independently encoded keyed reference. |
| Differing md comparison | A different, valid public policy returned 1 with the unequal-wallet verdict. |
| Protected destination, matching policy | The attempted publication reached the read-only filesystem barrier and returned 32. |
| Protected destination, differing policy | md reported the unequal verdict and then reached the same read-only write barrier, returning 32. The separate, previously populated backup retained its exact bytes. |

The address observations establish silent acceptance on these two routes. The inference that the option is unused also relies on the route dispatch and option consumers in toolkit `36240d65`, `cmd/restore.rs` and `cmd/verify_bundle.rs`. The test uses the correct address for both cases. This run did not exercise the supported multisig-template search. The md observation directly establishes an attempted publication. Overwrite on an ordinary writable destination is an inference from the publisher in `crates/md-cli/src/cmd/descriptor.rs`. The fixture directory and backup were distinct and mounted read-only throughout the publication probe. Executable SHA-256 prefixes were md `fe8380981e1b3327`, mk `cdaf02376b4f463d` and mnemonic `b84d19547e977d90`.

## Chain and signer review

I reviewed the issuer, recovery and runner scripts. The issuer independently derives funding descriptors from original entropy. Its node stops before only blocks and chainstate are copied to a separate datadir. The recovery sandbox checks the absence of wallets and the creator oracle, receives its own kit read-only and scans both policy branches. The host compares actual confirmed inputs, addresses and derivation labels by outpoint after recovery. Neither the creator wallet nor its oracle is handed to the holder. When I inspected the initial sandbox, the shared runner source contained the expected fixture labels. The holder code derives these labels from PSBT paths. The source exposure qualifies claims about complete blinding to fixture parameters.

Two earlier false-pass risks were corrected in the drill during review. The first outer comparison independently matched two sets and could miss swapped branch labels. It now checks each funded outpoint with its address, branch and index. The original negative-signer check accepted any altered transaction rejected by the node. The revised holder code checks for one signature in each input per signer, matches those two distinct signatures to the two in each final input, submits the partials individually to Core, and requires the completed transaction to enter the mempool. This passage describes inspected assertions. The live chain result belongs to the end-to-end drill run.
