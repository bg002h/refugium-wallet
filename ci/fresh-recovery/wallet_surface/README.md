# Refugium wallet fresh-input drill

> **Not version 1 yet.** This software has not reached v1 and has not been
> formally released. Backward compatibility and availability are not guaranteed.

Run `wallet_surface/run.sh` from a prepared five-tool environment. Set `CORE_BIN` to Bitcoin Core 31.1's bin directory, `MR` to the mr CLI, and `MR_SITTING` to its physical-backup-capable sibling. `FIVE_TOOL_ENV` can provide the latter two settings. Linux needs Python 3, bubblewrap, util-linux user/mount/network namespaces, writable tmpfs at `/dev/shm`, the wallet's pinned Rust toolchain, its normal native build dependencies and Cargo nextest. The GUI uses Slint's testing backend without a display server. The window's approved route ("Approve and start sitting") is checked as far as the real helper and its offline finalizer, which refuse the harness's line terminal before any draw; the funded A and B kits come from the real helper on a pty: `scripts/offline-sitting-journey.py ab` types its SI-1 to SI-10 screens (approval route) while one wallet window imports each result. `scripts/offline-sitting-journey.py` also drives the Brian and Liz journey.

`prepare.sh` reconstructs the tested wallet tree at the revision in `wallet-tests.rev`. It fetches the public upstream base `e517af61440e9140c7caadc0f73251be1b6fcc55` from `WALLET_DRILL_SRC` when supplied, otherwise from the official refugium-wallet repository. The small Git bundle carries the earlier recovery fixtures and all five commits on top of that base. Inspect the changes with `git -C "$(wallet_surface/prepare.sh)" log -5 --stat`. Preparing a clean source checkout and fetching locked dependencies are the only steps that may require network access. `FRESH_WALLET_SRC` selects another integrated checkout explicitly. `FRESH_WALLET_BUILD_ROOT` and `FRESH_WALLET_TARGET` select disk locations for source preparation and Cargo builds.


For PR and nightly builds, `prepare-head.sh <clean-wallet-checkout>` applies the integration-test changes to the supplied product revision in a separate checkout. It brings the original recovery-test prerequisites when those are absent and preserves an already integrated wallet test tree. A merge conflict fails the job. Use its emitted path as `FRESH_WALLET_SRC` to exercise that product head.

One Slint AppWindow starts three ceremonies through its normal new-wallet action. Each opens the real sitting through the production launcher. The first helper is interrupted after it displays a plate. The GUI attempts a read, then starts two successful sessions, A and B. The driver supplies independently sampled coin flips for the root and the independent seat, checks the displayed words against the expected draws, reads back the physical copies, and compares receive and change addresses for A and B. A's backup alone goes to the funded CLI holder drill. After the issuer's files are removed, a separate GUI process runs in a new mount and network namespace with only the public kit, the test executable and system runtime files. It reads A's recipient public files and reproduces both funded index-1 addresses and both index-0 controls.

The issuer's policy is configured through the live wallet model. Wallet creation uses a scripted signet tip and the real minting API. An isolated Bitcoin Core regtest funds and mines the corresponding test-network scripts. The picker and terminal transport are automated, and device rendering, camera inputs, system clipboard implementation, crashes during file persistence and physical hardware acceptance are outside this case. Test inputs and transcripts stay in an owner-only tmpfs directory. The canary assertions cover complete draws and word sequences regardless of ASCII case or whitespace in the public exchange files and holder exports, plus writes to the GUI clipboard adapter.


### Nightly Owner and heir spend

Scheduled and manually dispatched Fresh wallet recovery runs add the Brian and Liz journey. The production GUI approves the Owner and heir preset, launches the sitting and reopens the accepted wallet. The TUI verifies the QR records optically decoded from the creator and personal kit screenshots. The funder uses the public account keys from the accepted handback to fund receive index 1 and change index 1 on Bitcoin Core 31.1 regtest.

Brian and Liz each receive a fresh network and filesystem namespace, their personal screenshot and a public payment request. Each reconstructs the wallet with `mr member`, locates the funded script and signs using only the private material in that photo. Brian spends immediately. Liz must fail to sign the immediate path. Her signed delayed payment must be refused for block 1,260,000 and confirmed unchanged in block 1,260,001. The test mines the preset’s actual height lock and keeps photographs, private inputs and Core state in temporary RAM storage. A control then hands each person the other's photograph; the signer must refuse before signing, with the wrong-holder error and no output.

Replay the wallet surface from a clean checkout on the private Linux runner:

```sh
DRILL_SOURCE_PROJECT=refugium-wallet DRILL_SOURCE_TREE="$PWD" \
  nix develop .#fresh-recovery -c ci/fresh-recovery/ci-fresh.sh nightly wallet
```

### Blind CLI discovery from Liz’s kit

Selecting `nightly cli` or `nightly wallet` runs the personal-kit journey once. A separate issuer funds a random change index from 1,000 through 1,999 and retains the expected outpoint. Liz receives only her freshly captured kit photo and a clean copy of the public chain at that block. She runs `mr export` for the Refugium wallet. For that Refugium wallet, both the main scan and its end-of-window probe must finish empty before the drill follows the printed next-window instruction. The heir derives the matching signing descriptor, builds a payment from the discovered coin, and signs it. The issuing node compares the outpoint, amount, change address and index to its own record and confirms the payment after the heir lock matures.

The test exercises one additional 1,000-address window. An empty window can also precede funds farther away. The scenario excludes auxiliary BIP85 child wallets.

### Visible GUI payment on a mature chain

Fresh-recovery's nightly `wallet` surface builds the debug GUI and its finalizer with the
test-only `test-regtest` feature. The normal GUI still rejects `--network regtest`.
The driver takes the Owner and heir preset as Brian does: its heir lock is fixed at
block 1,260,000 (A3 passes step 3 by). The spending restore's private chain climbs to
that block in about two minutes, holding Core's clock at the later of the wall clock and
the tip (`setmocktime`), and a restart of the climbed chain starts on that clock
(`-mocktime`); `scripts/test_mature_climb.py` tests both. An unexpected lock
warning stops this drill. The separate personal-kit drill keeps its default
preset and tests early rejection. The GUI backup journey keeps the signet run
(`--visible-wallet`).

Creation and both clean restores must agree with the address derived by
Core from the public account keys and the chosen policy. The spending restore
receives a coin and the private chain advances to the deadline. The GUI builds
a payment and each isolated holder signs that exact PSBT independently.
The check requires unchanged transaction identity, the right P2WSH branch
for each holder and a positive Core `testmempoolaccept` for both alternatives.
Neither transaction is broadcast. The signer is the kit test harness.
`mature-evidence-check.sh` requires exactly one EVIDENCE line per holder and no
failed stage; `test-mature-evidence-check.sh` (rows E1-E3) is run by hand.
