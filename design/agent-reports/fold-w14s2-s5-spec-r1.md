# Fold of S5 spec review r1

Fold commit: see `git log` (subject "spec S5: fold review r1 (I-1..I-3, signer line)").

## Edits
- I-1: `<n>` replaced by `<L>` in the lead, five gui-cmd blocks, Values, test-table rows; rows use `set L=B`, `file seed-B.txt` (bacon x23 + voice). Gate: `vals.get("L")`, unset-value regex widened to `<[A-Za-z]+>` (old `<[a-z]>` missed `<L>`), cmdtext plant and header updated.
- I-2: record command uses `<c>` and `<net>`; Values text per report; row S5-C09 (mainnet, coin 0); signet rows now `set L=B i=N c=1 net=signet`; s5_record_command row names the signet and mainnet cases.
- I-3: `2>/dev/null` dropped from final-word and record; both recovery texts added; the two false stderr sentences removed (":252-253" parenthetical deleted; ":270-271" "prints nothing" now "prints an error and no record" plus the recovery text).
- Signer line: Brian's text exact; renamed "The signer line" (gate does not pin the name); lockstep in "Each seat's key" list item, s5_record_command row, S5-13 item 2, STOP-4, FOLLOWUPS `s5-spec-manual-pages` (this resolves M-4).
- Row S5-C08's title left unchanged (M-3 deferred). Lead and recovery-text wording are the report's, with line breaks only.
- Judgement noted: STOP-4 got a short clause naming the signer line; the report gave no text for it.

## Gate
`bash scripts/s5-spec-gate.sh`: before rc 0 (cmd rows 8); after rc 0: `cites 24, W 10, U 5, mr rows 6, gui-cmds 5, cmd rows 9, failures 0`. `--self-test`: all 10 plants caught.

## Commands run by hand (mnemonic, signet B seed = bacon x23 + voice)
- final-word on bacon x23: bacon cupboard double jelly neutral review smile voice; wc -w 24.
- record c=1 signet i=0 / i=2: S5-C06 / C08 records, rc 0. c=0 mainnet i=0: `[4fcfb6de/270028h/0h/0h]xpub6CjV...` equals S5-C09, rc 0. `--network main`: rc 1.
- typo word (bacn): error "unknown BIP-39 word at position 22", rc 1, visible on stderr.

## FOLLOWUPS filed (deferred-minor, owning phase S5 build)
s5-spec-r1-m1, s5-spec-r1-m2, s5-spec-r1-m3, s5-spec-r1-m5, s5-spec-r1-n1.
