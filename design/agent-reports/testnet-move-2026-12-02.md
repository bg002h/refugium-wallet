# Funded Move forward

The installed desktop wallet created two unsigned PSBTs from confirmed test coins. I signed and confirmed the first with Alice’s practice key. The second remains unsigned and both of its inputs remain unspent.

The Linux build was 1c662922. Bitcoin Core 31.1 ran on a new private signet with an OP_TRUE challenge and with peer networking disabled. The node mined 104 real blocks. The workflow used no mocked heights, coin values, wallet reads, or transaction builders. The private chain is separate from public Testnet4.

Alice’s creator and Bob’s heir keys came from the repository’s disposable 24-word practice vectors. The two-seat card was minted with the heir’s initial height at 11,000 and a 52,560-block epoch interval. The installed wallet restored both public key plates, verified both seats and imported watch-only descriptors. The set ID was 5b590102d37c4dcd.

At block 102 the faucet had paid 5,000,000 sats to Origin. I cancelled one proposed move and confirmed the original outpoint was still unspent and the mempool was empty. I rebuilt the proposal and saved its 672-byte PSBT. The GUI’s reviewed output of 4,999,722 sats plus the 278-sat fee equalled the source. The wallet keyed the Origin output to Alice’s always-available spending path.

In a separate Core wallet I imported the disposable Alice signing key for the source descriptor, signed and finalized the exact saved PSBT, checked mempool acceptance and broadcast to the isolated node. Core confirmed transaction 25f5504026cdbde80e504477d8baaf805b291cf23c43a09151d12d2abfb938e2 in block 103. The wallet recheck showed Origin empty and Epoch I funded.

The empty Origin screen still urged the holder to move its coins before the heir’s opening block. Its own Move forward button was correctly disabled. The captured page records the conflicting guidance in the tested build.

Epoch I generated a second receive address. The faucet paid another 1,300,000 sats there and block 104 confirmed it. The installed GUI’s 1,049-byte second PSBT used both Epoch I outputs, omitted the spent Origin outpoint, and had one Epoch II destination. An independent mr member derivation and Core deriveaddresses reproduced the output address. The sum was 6,299,722 sats in, 6,299,272 sats out and a 450-sat fee.

The local PSBTs are in .build/testnet-move/move-forward.psbt and .build/testnet-move/move-epoch2.psbt. The public walkthrough includes the GUI and Core results. Seed phrases, private keys, authentication cookies and binary PSBTs are absent from the published folder. The isolated node was stopped after the checks.
