# Fold: FIX_gui_reopen_unengraved r1 (Sonnet judgement fold)

- Folder: Claude Sonnet 5.5 (claude-sonnet-5-5), 2026-11-16. Worktree /scratch/cache/wt-rw-fix-reopen, branch fix/reopen-unengraved. Not pushed.
- Commits: 81f8262 (I-1), db94b3e (I-2), 85b2ddc (old-format removal, damaged-file row, holder words), 45d6e45 (gate line), 91e8820 (FOLLOWUPS).

## Judgements made (not spelled out in the brief)
1. New row name for the damaged-file row: `sl5_damaged_setup_opens_plates` (replaces `sl5_old_setup_opens_plates`; same legs, "16 bytes" leg now "24 bytes"). It is a guard: RED-1's regex and its "5 tests run: 1 passed, 4 failed" count were renamed only, NOT re-run. Reverse if you want another name.
2. Holder words applied mechanically: "Continue the setup" -> "Continue the Refugium" (every occurrence, T30, S9, rows, ruling line 7); "Minted setup, not engraved" -> "Minted Refugium, not engraved"; T31 "this setup's card" -> "this Refugium plate" (a rewording: the possessive is dropped). "Continue the Refugium" reads oddly; Brian may want to see it.
3. Rows count: fourteen (S5 "thirteen" -> "fourteen", §7 gate line trace rows 65 -> 66), from the new `sl5_continue_consented`; the damaged-file row is a rename.
4. §3 header says no consent is ticked; added "(`sl5_continue_consented` ticks one)".
5. I-2's optional consents-byte leg in `sl5_mint_keeps_inputs` was NOT added (the review says "can"); `sl5_continue_consented`'s RED is a compile failure, recorded as not run.
6. D11 rewritten as "A damaged file", fail-closed to Restore step 3, no question; "Brian's file" consequence and "Migrating old-format setups" bullet removed. Restore-made setups are not mentioned (S4 "any other finished setup opens as §SL-10" covers them).
7. Added a coverage-map row for `sl5_continue_consented` and the §4 "wrong builds" bullet for I-2; §4 holds the I-1 probe command and output in full (Haiku Q5).
8. No Minor was moot after the old-format removal; all of M1-M6, N1, concern filed. M3 notes it needs a ruling (a holder text).
9. The delta tool /scratch/cache/rw-fix-reopen-tools/apply_spec_delta.py hardcodes the old S9 strings ("Continue the setup", "Minted setup, not engraved") in the spec copy; the gate does not check them, but the tool needs the new words before the GREEN commit applies S9. The brief's `SPEC=<copy>` form does not work: the gate takes the spec as a positional argument and needs `SL_BASE_REV=9565dc06`.

## Grep (FIX after fold)
- "17 bytes", "of 17", "16 bytes", "old format": 0 matches.
- "02fa78a": 5 lines (L4 base, L14 D1, L25 D12, L86-88 RED section, L159 coverage), all legitimate base or old-build references.
- Quoted holder texts with "setup" or "card": none left in T30, T31, buttons, list kind. Remaining quoted hits are spec cite text ("a finished setup with no plate record", "Continuing a minted setup", "The card's close question") and the fallback name "Finished setup", all existing spec text.

## Gate
`FOLLOWUPS_FILE=design/FOLLOWUPS.md SL_BASE_REV=9565dc06 bash scripts/spec-saveload-gate.sh /scratch/cache/rw-fix-reopen-r1fold2/spec.md`
-> `cites 88, trace rows 66, errata 35, tests-that-change 14, stops left 0, build-impact slugs 9: 0 failures` (output /scratch/cache/rw-fix-reopen-r1fold2/gate.txt). Covers the spec gate only.

C / I / M / N: 0 / 0 / 0 / 0
