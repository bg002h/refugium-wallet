# Below-threshold privacy of ms1 shares

Both writers fail perfect below-threshold privacy for eight of the ten seed-payload shapes. Standalone also fails for its 32-byte hashlock preimage API. The issue affects the final partial five-bit symbol. At every supported threshold, some set of one fewer than the threshold can carry information about that symbol. The analysis provides no evidence of complete secret or wallet recovery.

## Revisions and public parameters

On December 5, 2026, GitHub's advertised HEAD for mnemonic-secret was `b64848b7b26aa2d1817b7d14ceba0442b61272c0` (ms-codec 0.10.2). Toolkit HEAD was `36240d65ec21c2c9346e2fe246bb5b8a3adaf147`, locking registry ms-codec 0.7.0. The harness checked the toolkit vendor manifest's package checksum against the lock and verified each listed file digest. Both normal split commands call the audited writers. Standalone additionally accepts Preimage through its public codec API. Toolkit's locked codec supports Entr and Mnem. [Standalone split](https://github.com/bg002h/mnemonic-secret/blob/b64848b7b26aa2d1817b7d14ceba0442b61272c0/crates/ms-cli/src/cmd/split.rs#L131-L147) · [Toolkit split](https://github.com/bg002h/mnemonic-toolkit/blob/36240d65ec21c2c9346e2fe246bb5b8a3adaf147/crates/mnemonic-toolkit/src/cmd/ms_shares.rs#L312-L325) · [Toolkit lock](https://github.com/bg002h/mnemonic-toolkit/blob/36240d65ec21c2c9346e2fe246bb5b8a3adaf147/Cargo.lock#L788-L791)

The privacy claim compares different secret values of the same wire length, holding threshold, public indices and share-set ID fixed. Wire length, threshold, index and the ID grouping shares are public. Length can reveal payload shape. The K-of-N writer selects its ID independently from the payload, and checksum characters are determined by each share's public header and payload symbols. Threshold zero emits an unshared single. [Standalone share writer](https://github.com/bg002h/mnemonic-secret/blob/b64848b7b26aa2d1817b7d14ceba0442b61272c0/crates/ms-codec/src/shares.rs#L101-L168) · [BIP 93 checksum and share format](https://bips.dev/93/)

## What the writer test measured

The test uses the actual public `encode_shares` API and a deterministic, test-executable-only randomness backend. Across 256 trials, it supplies exactly balanced input for every contiguous five-bit window. For each of the writer's independently drawn defining shares, it counts the values seen in every payload symbol. Each complete symbol used all 32 values exactly eight times. The final symbols had the following support sizes on every tested threshold and language.

| Secret input bytes | Entr, 1-byte prefix | Mnem, prefix + language | Preimage, 1-byte prefix |
|---|---:|---:|---:|
| 16 | 2 | 16 | — |
| 20 | 8 | 2 | — |
| 24 | **32** | 8 | — |
| 28 | 4 | **32** | — |
| 32 | 16 | 4 | 16, standalone only |

Entr and Mnem use the `entr` single tag. A standalone preimage single uses `hash`. Threshold shares carry the random ID. In both revisions, each defining share begins as random bytes of exactly the length of the secret envelope. The byte serializer completes its last five-bit symbol with zeros. If `r = (8 × wire_bytes) mod 5` is nonzero, the random symbol therefore has exactly `2^r` possible values. This is an exact consequence of the source. The fixture exercises all of those values. [Standalone envelope](https://github.com/bg002h/mnemonic-secret/blob/b64848b7b26aa2d1817b7d14ceba0442b61272c0/crates/ms-codec/src/envelope.rs#L252-L278) · [Standalone serializer](https://github.com/bg002h/mnemonic-secret/blob/b64848b7b26aa2d1817b7d14ceba0442b61272c0/crates/ms-codec/src/codex32/mod.rs#L428-L458) · [Toolkit writer](https://github.com/bg002h/mnemonic-toolkit/blob/36240d65ec21c2c9346e2fe246bb5b8a3adaf147/vendor/ms-codec/src/shares.rs#L144-L168) · [Toolkit serializer](https://github.com/bg002h/mnemonic-toolkit/blob/36240d65ec21c2c9346e2fe246bb5b8a3adaf147/vendor/ms-codec/src/codex32/mod.rs#L390-L408)

For standalone, 360 of 448 payload/threshold combinations failed the full-field mask test. For toolkit, 352 of 440 failed. Both had 88 balanced combinations. These counts treat all ten Mnem language codes separately. Both builds completed and the runner exited 1 as designed. The runtime test requests N=K. The following arguments extend coverage to all allowed N and subthreshold share counts.

## What follows for fewer than K shares

Assume fresh independent uniform random bytes, the model intended by the separate OS randomness draws. For a complete symbol, fixing the secret evaluation and independently choosing K−1 uniform defining values samples uniformly among all degree-less-than-K polynomials with that secret evaluation. For any *m* distinct issued indices, 0 ≤ *m* < K, each possible tuple of observed field values has exactly 32^(K−1−m) compatible polynomials per secret. This follows by interpolation at *m*+1 distinct points. Independence across complete symbol columns extends the result jointly. This covers every legal K from 2 to 9 and every N from K to 31. It covers the whole payload for the two aligned shapes in the table. [Field interpolation](https://github.com/bg002h/mnemonic-secret/blob/b64848b7b26aa2d1817b7d14ceba0442b61272c0/crates/ms-codec/src/codex32/mod.rs#L328-L366)

For a partial final symbol, its allowed values form a nonzero proper binary subspace of GF(32). Independent secret values would have to induce the same distribution on each subthreshold observation. For this linear construction that requires every secret-induced change to lie in the image of the random masks. The condition fails for at least one (K−1)-position projection even within the first K issued positions. It therefore fails for every allowed N.

The reason is algebraic. Multiplication by any field element other than zero or one moves a proper nonzero binary subspace of GF(32), since the multiplicative group has prime order 31. For privacy of every (K−1)-position projection, the secret's contribution to the first derived position and each defining mask's contribution would have to occupy the same scaled subspace. Their nonzero interpolation weights would therefore all have to agree. For even K, equal weights cannot reproduce the constant polynomial in characteristic two. For odd K, equal weights must all be one and would fail to reproduce the index coordinate. The secret index has its high bit set, while the first K issued indices all have that bit clear. [Index selection](https://github.com/bg002h/mnemonic-secret/blob/b64848b7b26aa2d1817b7d14ceba0442b61272c0/crates/ms-codec/src/shares.rs#L22-L34) · [Field and index encoding](https://github.com/bg002h/mnemonic-secret/blob/b64848b7b26aa2d1817b7d14ceba0442b61272c0/crates/ms-codec/src/codex32/field.rs#L64-L80)

With zero shares the observation is empty. For every count from one through K−1, sets containing only independent defining points remain secret-independent. Other subsets of partial shapes can depend on their indices. The proof establishes failure of the universal privacy promise at K−1, and gives no blanket leakage claim at each smaller count. Across fewer than K shares, any content dependence from this defect is confined to at most the *r* meaningful bits of the last symbol when comparing fixed-length payloads. Its support size alone does not measure an individual subset's loss. Threshold refusal in a combine command tests access through that command and supplies no privacy proof.

## Remediation and periodic test

Draw each of the K−1 random defining payloads as independent uniform **five-bit field elements across its entire wire payload**. Preserve canonical byte serialization for the actual secret, and compute the ordinary share checksum after placing the random symbols. Existing share sets retain their original distributions. Remediating the toolkit also requires updating its dependency and vendor lock to a corrected version. The test's marginal checks guard the writer's full-field sampling contract. They supplement source review of draw independence and the interpolation proof. A materially different sampling algorithm may require a different deterministic test generator.

From the audit workspace, run the following against the two source checkouts. The runner builds both self-tests offline in a temporary directory and exits nonzero when either mask distribution is deficient.

```sh
bash five-tool-drill/tests/share-privacy/run.sh \
  .build/five-tool-src/mnemonic-secret .build/five-tool-src/mnemonic-toolkit
```

[Writer test](../../tests/share-privacy/mask_support.rs) · [Offline runner](../../tests/share-privacy/run.sh)
