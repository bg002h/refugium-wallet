# Review of c4b7ca0 (Preset tests line-ending independent)

No Critical, Important or Minor findings. Worktree clean after the plants (git status empty).

Normalisation: `.replace("\r\n", "\n")` is applied to the whole file text right after read, in both tests. The later `find("\n```")`, the block opener `"```text {id}\n"` and `find("\n}\n")` then see the same text as on Linux. Nothing else changes.

Plants, run on CRLF copies of the three input files (`sed 's/$/\r/'`):
- CRLF only, no plant: pm_step2_multi_role_on_screen, pmp_texts_in_spec_ui, pm_request_values and the other pm_* tests all PASS.
- SPEC_ui `` ```text PT-3 `` opener renamed: pmp_texts_in_spec_ui FAILS, "PT-3: not a text block of SPEC_ui".
- PT-3 body first character changed: pmp_texts_in_spec_ui FAILS with the same message.
- `mouse-cursor` line (create.slint:604, inside TickBox at 575) deleted: pm_step2_multi_role_on_screen FAILS, 1 failed. I did not read the failure message, so the "TickBox lacks the not-allowed cursor" push is inferred from the test.
- mr-row PM-01 `role creator=...` line deleted (SPEC_preset_multi_role.md:313): pm_request_values FAILS.

Report claim on pm_mr_row / pm_request_values: TRUE. It passes under CRLF unmodified. It uses `lines()` and `trim()`, and `find("\n```")` still matches inside `\r\n```. It still fails when a row line is removed under CRLF.

Other readers of SPEC_ui (spec_folded, create_round.rs:2535) fold whitespace, so they are CRLF-safe. The `read()` helper at :503 is not a spec reader.

Nit: the first attempt of my own plant deleted a prose line (SPEC_preset_multi_role.md:16) and correctly changed nothing. That was my error, not a test gap.

0 Critical / 0 Important / 0 Minor / 1 Nit  (the Nit is my own mis-plant and needs no action; no findings from the fix commit)
C / I / M / N: 0 / 0 / 0 / 0
