# Author report: W14S2 S6 spec (Backup kits)

Branch `spec/w14s2-s6` from rw 8b0d8d16. Spec commit 9d78155
(design/SPEC_w14s2_s6_kits.md, scripts/s6-spec-gate.sh, FOLLOWUPS, CI code-docs lists).

## What each section decides

- S6-0: the cite form `(at <repo>:<path>@<commit>:L<n> "<anchor>")`, the citations block
  (rw 8b0d8d16, staging 53776c35, mr e329ab29, coord a1331dca), scope (Build my own step 6).
- S6-1: the order of items on step 6.
- S6-2 (K1, W56): title "Backup kits" and the walk's intro, exact (S6-T1, S6-T2); rail title
  left to STOP-2.
- S6-3 (K2): "<row title>'s kit (<role>)" when a person has more than one kit, read from
  mr's kit headers by token (S6-T3).
- S6-4 (K3, W92, W65): the emergency-plate line, template and example (S6-T4), shown only
  when the creator kit's ms1 line lists both letters; W65 moot (no holderless key on Build
  my own).
- S6-5 (K4, W67): sealing follows the Heir role only; Sealed (default), Open, Executor per
  Heir row; rows S6-M02 to S6-M05.
- S6-6 (K5): "Save this kit's notes" beside "Show this kit's notes"; whole-file Save kept;
  saved states S6-T5 (whole file) and S6-T7 (per kit), PROVISIONAL words; open behaviour
  in STOP-4.
- S6-7 (K6): the closing line exact (S6-T8); place in STOP-3.
- S6-8 (W63, W66): kits from paths, seats and roles; no grown seed reaches step 6.
- S6-9: mr refusals reachable from the kit request: none (S4-M14, S6-M05, S6-M06, S5-M03
  are each pre-empted by an earlier gate); 8 mr rows, 1 verify row, 1 mr-cmd row.
- S6-10: errata S6-E1 to S6-E7.
- S6-11: tests that change (2 today; 3 if STOP-2 is answered (b)) and 8 new tests.
- S6-12: build impact, 5 FOLLOWUPS lines.
- S6-13: STOPs. S6-14: what the gate checks and does not.

## Rulings against spec text (S6-10)

- S6-E1 (K1): S4 step 6 title "What each kit gets" and its kept intro -> "Backup kits" and the K1 intro. Why: "Use proposed text."
- S6-E2 (K2): SPEC_ui card title "<row title>'s kit" and S4-9's multi-role change -> "<row title>'s kit (<role>)" per kit. Why: Brian "A".
- S6-E3 (K4): staging "kits whose paths open only after a wait are sealed" -> sealing follows the Heir role only. Why: "I agree with your recommendation for a".
- S6-E4 (K5): SPEC_ui "Keep a copy" Save keeps its label after a save -> a saved state. Why: Brian's K5 words, quoted in the spec.
- S6-E5 (K6): SPEC_ui item 6 "Last, the note" -> K6's line joins the page (place: STOP-3).
- S6-E6 (K3, W92): no text contradicted.
- S6-E7 (W65, W66): staging's holderless-key and grown-seed lines bind later stages; no S6 text.

## Gate output

First run (RED):

    FAIL cite rw:design/SPEC_w14s2_s4_create.md@8b0d8d16:L729-L729: anchor "with one change for a person of" not there
    FAIL 4 `(at …` cites not of the form (at <repo>:<path>@<commit>:L<n> "<anchor>")
    cites 12, texts 8, W 10, mr rows 8, mr subcommands 4, failures 2

Fixed (L726; a cite closed with ";" instead of ")"; prose `(at <repo>` excluded). Final:

    cites 13, texts 8, W 10, mr rows 8, mr subcommands 4, failures 0

Self-test: 15 plants (cite, k1title, k1intro, k2title, k3line, k3tmpl, k6line, witem,
test, mrout, mrabsent, mrexit, verify, mrcmd, subcmd), 15 caught.
ci/code-docs-check.sh: ok (26 listed as code). ci/run-decision-test.sh: 80 passed, 0 failed.

## STOPs (in the spec, S6-13)

- STOP-1: K5/K6 on Build my own only, or also the preset step 5? Rec (a) Build my own only.
- STOP-2: rail "Plate plan" / "Continue to Plate plan" -> "Backup kits"? Rec (b) yes; draft keeps (a).
- STOP-3: K6 line's place among items 3-6. Rec (b) last, under the "Create ends here" note.
- STOP-4: per-kit Save behaviour (a) file name, (b) consent gate, (c) re-press and dialog texts, (d) saved-state lifecycle, (e) "Saved to" line, (f) plain Kit card. Recs in the spec.

## Not covered by the gate

Layout, roles, colours, spoken form; PROVISIONAL words S6-T5 to S6-T7; the build; the new
tests; the STOP answers; the save dialog; mr's kit rule beyond the rows; cites without
`(at …)`; mr flags (only subcommand names); the FOLLOWUPS entries (checked by hand:
`s6-emergency-key-own-kit` holds the brief's text and owning phase exactly).

## Deviations

- WORDING_REVIEW.md lives in mnemonic-refugium, not rw: the new wordings are listed in
  FOLLOWUPS `s6-wording-review` (S6-W1 to S6-W4) for the coordinator to carry over, as
  `s4-close-c11-wording-review` did.
- The coordinator catalog row (scripts/catalog/refugium-wallet.tsv) for s6-spec-gate.sh is
  in another repo and is not updated; rw's scripts/README.md row is.

Critical 0 · Important 0 · Minor 0 · Nit 0 · STOP 4
