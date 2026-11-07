r2: 0C/0I/1M/0N

# Review r2 of the W14S2 S5 spec (fold 8792171, Sonnet medium)

Scope: fold 8792171 only. Question: does it fix r1 I-1, I-2, I-3 without a new defect? Answer: yes.

## What I ran (as the spec prints it, bash, scratch dir inside the worktree, since removed)
- final-word on bacon x23 in seed-B.txt: rc 0, the 8 words bacon cupboard double jelly neutral review smile voice. Stderr shows exactly two warnings, so "It prints two warnings first" is true.
- `cat >> seed-B.txt` of voice, then `wc -w`: 24.
- Record, signet c=1: i=0 gives `[4fcfb6de/270028h/1h/0h]tpubDD17...qigtRSY4qi` (S5-C06 text); i=2 gives `[4fcfb6de/270028h/1h/2h]tpubDD17qLHG9tqnRhyh...` (S5-C08 prefix); mainnet c=0 `--network mainnet` gives the S5-C09 xpub6CjVc7r...D4o line, all rc 0/0.
- Bad last word (zoo): "BIP-39 checksum failure", no record, pipeline rc 1. Matches "prints an error and no record and exits 1".
- Typo path: a 22-word file gives "got 22 words", rc 1. A misspelled 23rd word gives "unknown BIP-39 word at position 22", rc 1. Position 22 is word 23, so "position 0 is word 1" is correct. Re-running `cat > seed-B.txt` overwrites the file, so the recovery text works.
- mnemonic `--network` accepts mainnet, testnet, signet, regtest. mr-codec `coin_type` is Main 0, others 1. Both match the new Values text.
- Gate `scripts/s5-spec-gate.sh`: cites 24, W 10, U 5, mr rows 6, gui-cmds 5, cmd rows 9, failures 0. The `<[A-Za-z]+>` unset-value regex and the `vals["L"]` count path are correct.

## r1 items
- I-1 fixed. Files are `seed-<L>.txt` in the lead, make-file, final-word, add-last, count and record. The letter is stable and distinct per card (S5-4 "a seed keeps its letter"; refusal of shared letters). So a removed person or an added role seed re-points nothing. grep finds no `<n>` and no "seed's number" left.
- I-2 fixed. `<c>` and `<net>` are decided and the C09 row passes.
- I-3 fixed. No `2>/dev/null` anywhere. Both recovery texts run as printed. No remaining "discarded stderr" sentence.
- Signer line: identical text in S5-7, the s5_record_command row, the FOLLOWUPS manual entry, and S5-13 item 2 (paraphrase "signer line with its Coldcard EDGE firmware text"). The S5-1 item 4 title says "signer line". No old "Coldcard line" or "signs with a Coldcard only" text is left.
- STOP-4 addition ("the signer line (a Coldcard needs EDGE firmware)"): correct. It is a pointer, not a second wording, and agrees with the ruling.

## Findings
### M-1 [fold] Stale letter file after a letter swap can feed another seed's record
Location: S5-6 Values paragraph ("a seed whose letter changes is made again, into its new letter's file") and S5-7 record command.
Scenario: seed X made into seed-B.txt, then X moved to C and seed Y moved to B. If the holder skips Y's make-file step and pastes Y's record command, it reads X's words from seed-B.txt, a wrong seat binding. Needs three unusual conditions: a letter change after making, a swap onto the freed letter, and skipping make-file. Fail-closed later: `mr verify` with the holder's own seed refuses it before the first deposit (r1 trace item 4). Graded Minor by the likelihood test. Not a regression: the `<n>` scheme was worse.
Fix text (optional): append to the Values paragraph "The folder holds one file per letter; when a letter changes, delete the old file before making the seed again."

Design note (ungraded): the record command's `<i>` is the plain seat index; mr's round-r path is 32*r+i. S5 says it grows no seed, so r=0 here.

C / I / M / N: 0 / 0 / 1 / 0 (all from fold 8792171)
