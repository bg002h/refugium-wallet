# Five-tool Bitcoin recovery drill

> **Not version 1 yet.** This software has not reached v1 and has not been
> formally released. Backward compatibility and availability are not guaranteed.

Run these tests on Linux with Bitcoin Core 31.1, Python 3.11+, bubblewrap with user/network namespaces, Cargo, the repository Rust toolchains, cargo-nextest and the vendored dependencies. Issuer and holder processes use private regtest nodes. The four-CLI case creates new random practice seeds on each run. The MR case uses the wallet project's repeatable practice sitting.

## Fresh wallet, GUI and engraving acceptance

Use `./run.sh fresh-pr` for the short run and `./run.sh fresh-nightly` for the coverage matrix. Individual surfaces have their own entry points. [Inputs, Linux prerequisites and replay instructions](fresh/README.md)

## When it runs, and what a red run does

The GitHub workflow `fresh-recovery.yml` runs the full matrix nightly (06:00 UTC, 23:00 Phoenix) and by dispatch, not on pull requests. The nightly run and a dispatch on main share one queue, and a dispatch on another branch queues per branch, so two runs never overlap; a running job is never cancelled; a queued run is replaced by a newer one.

A red nightly or dispatched run opens one issue labelled `fresh-recovery-red`, or adds a comment to the one already open. The text gives the run link, the event, the date, the tested revisions of all nine repositories and which of them changed since the last green run. The next green nightly or dispatched run closes that issue with a comment naming the run. The issue gates nothing: it only makes a red run visible. The logic is `alert.sh`, tested by `tests/alert-test.sh` (`bash ci/fresh-recovery/tests/alert-test.sh`). Each run uploads its revisions as the `fresh-revisions` artifact (90 days); `ci-fresh.sh` records the GUI and engraving checkouts beside the seven that `prepare.sh` records.

## Nightly GUI backup journey

**GUI backup journey** runs separately at 06:30 UTC and supports manual dispatch. A failed user journey makes that workflow red. It has no pull request or release trigger. From the wallet repository root, replay the checked-out commit with:

```sh
DRILL_SOURCE_PROJECT=refugium-wallet DRILL_SOURCE_TREE="$PWD" \
  nix develop .#fresh-recovery -c ci/fresh-recovery/ci-fresh.sh nightly gui-journey
```

The production GUI creates Brian and Liz’s wallet and launches the sitting. After the creator and personal photos verify, the test follows the original window through handback to Receive. Two clean GUI profiles recover the same wallet from the photo. One receives only public key plates, the wallet card and public checks. For the other, the offline helper reconstructs the public transfer from seed plates and the wallet card. Each Receive screen must display the first external address derived independently by Bitcoin Core from the issued accounts and the owner-and-heir policy. Closing and reopening the created wallet fails the creation case.

The spending case funds the displayed address on a private signet, then uses Send to build and save a payment. Each signer gets the exact unsigned transaction and its own photographed kit. Core checks the owner’s signed payment for mempool acceptance. The heir must independently finalize the payment with the required absolute locktime. The separate CLI regtest drill exercises chain maturity and confirmation. Raw photos, scanner input and payment files stay in temporary RAM directories.

## Run it here

From this directory, `./run.sh` runs the blind CLI spend, MR custody spend, verification contracts and the deterministic share-writer checks. It runs subsequent groups even after a failure and exits nonzero if any selected group fails. To also run the existing wallet recovery suite and all MR CLI Core spend tests:

```sh
./run.sh cli mr contracts privacy mr-full
```

For a recorded build, the prepared environment identifies all binaries and source checkouts:

```sh
FIVE_TOOL_ENV=/scratch/code/codex-tmp/.build/five-tool-checkouts.9F6r4kbh/environment.sh ./run.sh
```

For a new review of **current upstream HEAD**, run `./prepare.sh --head` first. It prints the exact invocation of `run.sh` for those builds. `./prepare.sh --pinned` builds the revisions listed in that script. They can differ from the revisions in this report. The preparation step records source commits, wallet test tree, and binary hashes in its new build directory. It reads the coordinator's local clones under `/scratch/code/shibboleth`. Override that root using `COORDINATOR_REPOS`. Until the prior wallet drill lands upstream, supply its local Git checkout with `WALLET_TEST_PATCH_REPO` if it is not next to this directory. Preparation applies its two test commits to a disposable wallet checkout when needed.

Set `CORE_BIN` to the directory containing the upstream 31.1 `bitcoind` and `bitcoin-cli` if using another machine. Each named group can be run alone, for example `./run.sh privacy`. A periodic job can run the same command and track its exit status. Use the environment file from a specific build for reproducible runs, or refresh with `prepare.sh --head` for new development.

## What each group checks

| Group | Pass condition |
| --- | --- |
| `cli` | An issuer uses ms, mk, md and toolkit to create a default keyless P2WSH 2-of-3 kit. Independent Core funding comes from the issuer's original entropy. The recovery process receives only the intended cards, printed instructions and public blockchain. Core confirms a single transaction spending both issued outpoints. The comparison checks receive/change branch, address, index and amount **per outpoint**. A separate run physically withholds a holder's seed. When the default path fails, the operator can try a kit-only alternate path, but a confirmed alternate spend still leaves this group red. |
| `mr` | The current sitting issues a root kit. An isolated funder uses the issue-time public addresses and funds both branches. Alice's process gets only her kit. It runs `mr child`, checks the full account public key and chain code for root-derived seats 0 and 2, and signs both inputs. Two root-derived signatures must be insufficient on the immediate branch. Bob's separate process receives his kit and a partially signed PSBT. His independent seat 1 must add the missing signature to both inputs and Core must confirm the transaction. The test also checks genuine public records swapped between seats, an incorrect seat check, and the scope reported when comparing a fully keyed md1 to a card carrying only a seat fingerprint. |
| `contracts` | Toolkit restore and bundle verification must reject an unrelated, valid same-network address on the tested routes or expressly refuse the unsupported constraint. A mismatched wallet comparison must exit before attempting to write a separate backup. A read-only mount catches attempted writes while preserving the file. Positive controls exercise the fixture address, matching bundle, and permitted publication path. |
| `privacy` | Both actual ms writers must give their random defining shares the full five-bit distribution at the last symbol for all tested lengths, payloads, languages and thresholds. A deterministic randomness backend is built only into the test executable. The test checks marginal distributions. The report treats independence and the implications for groups of fewer than K holders separately. [Cryptographic review](design/agent-reports/share-privacy.md) |
| `mr-full` | Both wallet layouts pass current and archived paper-kit recovery, and the MR CLI passes its full Core regtest spend suite. These complement the separately sandboxed root and independent holder. |

## Results at the December 5 revisions

| Check | Observed |
| --- | --- |
| CLI default | **Failed.** `md descriptor --from-mk1` exited 2 on the default keyless policy and its three genuine MK1 cards. |
| CLI alternate | **Confirmed.** The holder used the same kit's decoded template, explicitly labelled account origins and full account keys. Both individually restored holders contributed one distinct signature to each input. Core mined the transaction spending receive 0/2 and change 1/3. With a holder's plate physically absent, the available signer signed each input once and Core refused the incomplete transaction. |
| MR | **Confirmed.** The full immediate branch required the independent seat. Both wrong-seat checks refused, and the tested fingerprint-only comparison identified the unchecked public keys. The scope is this particular policy and comparison direction. A delayed branch of the fixture has different spending conditions. |
| Verification contracts | **Five controls passed, three assertions failed.** Toolkit returned success and identical output with the unrelated address on both routes. Md returned I/O exit 32 after the read-only mount intercepted an attempted publication following a mismatch. Comparison without publication returned mismatch exit 1. |
| Share privacy | **Failed in both builds.** The test found deficient final-symbol randomness in 360 of 448 standalone cases and 352 of 440 toolkit cases. These are test-case counts, not entropy-bit counts. Eight of ten seed payload type/length combinations are affected. At every supported K from 2 to 9, some group of K−1 shares on an affected layout can carry information about the final partial symbol. Complete seed recovery from fewer than K shares was not demonstrated. |

The software builds were md `14a8fa40`, mk `35e68094`, ms `b64848b7`, toolkit `36240d65`, mr `7b712970` and wallet `e517af61`. The wallet test checkout adds the two previously reviewed recovery-drill test commits, `2fd1ab5a` and `46a4966c`. Independent agents issued and recovered the four-CLI kit, reviewed the false-pass controls, and analyzed the sharing construction. The MR holder roles ran as separate software processes. The spend tests used empty fixture passphrases and software signers. Device and human acceptance remain separate.

[Issuer report](design/agent-reports/issuer.md) · [Blind holder report](design/agent-reports/holder.md) · [Independent controls review](design/agent-reports/controls.md) · [Cryptographic review](design/agent-reports/share-privacy.md)

The extended run passed all six current/archived wallet cases and all 31 MR Core-spend cases. The full run log includes the public regtest transaction IDs, the mined block for the four-CLI spend, the exact refusal results, and both mask distributions. [Run log](../.build/five-tool-final.log)

## Reviewed remediation candidates

The December 5 table above records the upstream baseline. The local fixes live in the `five-tool-fixes` sibling directory. To rerun the same five groups against the candidate binaries, from this repository run

```bash
FIVE_TOOL_ENV="$(realpath ../five-tool-fixes/environment.sh)" ./run.sh cli mr contracts privacy mr-full
```

The runner checks the binary digests before starting. For toolkit's Git-pinned codec, the privacy check reads the locked revision from the standalone ms checkout and compares every vendored Rust source file against that tree. A checkout running this configuration must contain the pinned codec commit. [Candidate revisions](../five-tool-fixes/source-revisions.txt) · [Candidate results and integration order](../five-tool-fixes/RESULTS.md)
