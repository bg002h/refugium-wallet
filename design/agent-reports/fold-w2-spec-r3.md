# Fold of W2 spec r3 (I-1..I-3, exact texts)

Authoring model: Claude Haiku 5.5 (claude-haiku-5-5), 2026-11-17. Transcription fold; no design judgement.

Worktree: /scratch/cache/wt-rw-w2-spec, branch spec/w2-mr-gui-sitting. Base head 1a0d0566375b4bab69f01a80d312accbcd475694.
Sources: design/agent-reports/review-w2-spec-r3.md (Findings I-1..I-3, Minor, Nit); design/agent-reports/architect-w2-r3.md (Point 1 = I-2 final texts, Point 2 = I-3 final texts).
No RED rows: this is a spec and FOLLOWUPS fold; the gate is the only check the brief names.

## Applied text per finding (spec: design/SPEC_w2_mr_gui_sitting.md)

- I-1 (reviewer text, unchanged by architect). Row w2_hot_brought_request, now L759. Old "a hand-back answering it whose Bob key is `key B` and whose `hot B 24 5 crash` block follows | request `hot_child "B:24"`, ..." replaced by "a hand-back answering it whose Bob key is `key K` and whose `hot K 24 0 educate` block follows (child letter E, free on this card; a fake api: `create` is not run) | request `hot_child "K:24"`, `hot_record ["K/24/0=educate"]`, `first_hot_child ["K"]`, Bob's role value lists `K` and ends `,hot`;".

- I-2 body (architect Point 1 final). §W2-12 "Closing check", L457-460. Old "(the stdout line / beginning `` `mr verify MR1_CARD `` that K16 prints)" replaced by the architect's span-rule text ("(the one backquoted span of `create`'s stdout ... with no action)").

- I-2 new table row (architect Point 1). W2-C-08 added directly after W2-C-07, now L623: "Refugium Wallet wrote no closing file: mr's output for this card does not hold exactly one phone wallet check command. In the sitting, type later. Make no deposit to this card until a phone wallet check passes."

- I-2 row w2_hot_mint_real Expected (architect's text, not the reviewer's), now L760. Old "its stdout holds the line beginning `` `mr verify MR1_CARD ``; ... no `KEY_` word" replaced by "its stdout holds exactly one backquoted span beginning `` `mr verify MR1_CARD `` that holds ` --hot-record `; the I8 built from that stdout has one `arg` per seat of key B after `--keys`, no `KEY_` word, the words `--hot-record` `B/24/5` and four `--hot-key` values, and no `--set-id`".

- I-2 row w2_closing_files Expected (architect, new), now L763. Old "...writes the same bytes and shows W2-C-02 |" extended with "; a fake api whose stdout holds no span beginning `` `mr verify MR1_CARD `` with ` --hot-record `, then one holding two: W2-C-08, no I8 at the closing-in path, W2-C-01 stays, no "Write the closing file again" |".

- I-3 body (architect Point 2 final). §W2-10, L335. Old "Text W2-V-01, with three actions:" (spans L334-335 at the wrap) replaced by "Text W2-V-01, with three actions. `<TITLE>` in W2-V-01 … W2-V-07 is the plate's engraved title ... `the phone wallet seed`. The actions:".

- I-3 row w2_verified_no_warning Expected (architect, new), now L748. Old "... Mint enabled |" extended with "; the hand-back fixture of w2_hot_mint_real (`hot B 24 5 crash`) with its `hot` block `verified no`: W2-V-01 `Plate HOT SEED D was not checked in the sitting (the phone wallet seed). …`, not `HOT SEED B` |".

Texts were copied from the architect's patch transcription (/scratch/cache/arch-w2-r3/patch.py), which I checked against the report text by reading both. The architect's transcription keeps report wrap points as line breaks inside the I-2 and I-3 body texts; I kept them so the result matches the reference.

## FOLLOWUPS lines added (design/FOLLOWUPS.md, appended at end)

owed-to-build (3):
- w2-trace-brought-request-letter (review I-1 line; owning phase W2 build (phase B)).
- w2-closing-parentage-span (architect's changed line, Point 1 final; replaces the reviewer's I-2 line; owning phase W2 build (phase B)).
- w2-plate-title-fill (review I-3 line; architect says it stands as written; owning phase W2 build (phase A texts, hot case phase B)).

deferred-minor (7), slugs derived from the report ids (w2-r3-<id>), Owed = the report's bullet verbatim (wrap joins only):
- w2-r3-m-1 (M-1), w2-r3-m-2 (M-2), w2-r3-m-3 (M-3), w2-r3-m-4 (M-4), w2-r3-m-5 (M-5), w2-r3-n-1 (N-1), w2-r3-n-2 (N-2).

Format notes: each entry follows the existing W2 entry shape (Tier, Status, Owning phase, Source, Owed). The owed-to-build entries end with "Closed by its GREEN commit." (the existing convention, from CLAUDE.md "a FOLLOWUPS line owed-to-build is closed by its GREEN commit"); the report text itself does not carry that sentence.

## Diff against the reference copy

`diff design/SPEC_w2_mr_gui_sitting.md /scratch/cache/arch-w2-r3/patched.md` -> no output, exit 0. Difference count: 0. Every applied text matches the architect's patched copy byte for byte.

## Gate

`bash scripts/spec-gate-w2.sh` (output at /tmp/claude-1000/-scratch-code-shibboleth-refugium-coordinator-coordinator/a624d816-90e8-4ae7-92a5-fc9ad0d10eec/scratchpad/gate-w2-r3.txt):

spec-gate-w2: cites 54, quotes 22, symbols 27, file keys and flags 63, texts 69, trace rows 48, stops 12, build impact 19; 0 failure(s)

(Matches the architect's expected count: texts 69, the unmodified spec gave 68.)

## Commits

- Fold: 407b85872ac8f091310a24ccc2712974c0c74d9f, "fold: W2 spec r3 I-1..I-3 exact texts (review r3 + architect)", with the gate line in the message and the three trailers. Files: design/SPEC_w2_mr_gui_sitting.md, design/FOLLOWUPS.md.
- This report: committed separately (SHA in the final summary). Not pushed.

## Questions for the coordinator (not decided here)

1. M-1 says "Extend that entry [w2-m-si05-verify-lead] to W2-SI-08". The extension text is not given exactly, so I did not edit the existing entry. I added w2-r3-m-1 as a separate deferred-minor line that cites M-1. Say if the existing entry should also be extended, and with what text.
2. Owning phase for the seven deferred-minor lines is not in the r3 report, so each reads "not assigned by the r3 report; coordinator to assign". The existing W2 minor entries use "Build my own wording review"; I did not copy that.
3. Slugs for the seven deferred-minor lines are derived from the report ids (w2-r3-m-1 etc.). Rename if you want other names.
4. The I-3 owed line ("RED row w2_verified_no_warning's new hot case") stands as the architect says, though the architect's own I-3 text puts the hot case fixture in w2_hot_mint_real's hand-back. Check that the RED row name is still right when the build starts.
5. None of the three architect "final texts" was a STOP: no anchor mismatch; all eight anchors matched exactly once.

Counts (C/I/M/N of this fold): 0/0/0/0; 7 deferred-minor and 3 owed-to-build FOLLOWUPS lines added.
