# GUI D23-3 STOP 7: the save dialog's texts

Raised by the D23-3 implementer (Opus). The build needs every text the
dialog shows.

## Question

"Save as text file…" opens PMD-4's in-app dialog. Which texts does it show
for: the path field's label, leaving the dialog without saving, the replace
question and its confirm button, and a write that fails?

## Where the spec is silent

- §8.3 Minted: "Save as text file…" (writes the panel's lines, in the panel's
  order, as UTF-8, to a path the holder picks; the save dialog starts at
  `kit-notes.txt` in the home directory and asks before replacing a file)".
- PMD-4: "an in-app dialog: a path field with the default name in the home
  directory, "Save", and the replace question."
- Row `create_step4_save_text_file`: "an existing file at the path asks before
  replacing it, and "Go back" writes nothing".
- No text gives the field's label, a way to leave the dialog, the replace
  question's words or its confirm button, or what a failed write (no such
  directory, no permission) shows.

## Options

- **A.** Field "Save to"; "Save" and "Go back"; the replace question "A file
  already exists at <path>. Replace it?" with "Replace" and "Go back"; a
  failed write "Refugium could not write <path>: <the OS error>." under the
  field, the dialog kept open, the card not counted as saved.
- **B.** Other words for any of these.

## Recommendation

A: "Go back" is the plan row's and the close question's word for not acting;
"Replace" names the act; a failed write fails closed (nothing counts as
saved, so closing still asks).

## Provisional build (replaced by the ruling)

A: the texts are constants in `refugium_view::create` (`SAVE_FIELD_LABEL`,
`GO_BACK`, `REPLACE_QUESTION`, `REPLACE_LABEL`, `SAVE_FAILED`). Switch: edit
the constants.

Every row continues: `create_step4_save_text_file` asserts the behaviour
(asked before replacing, "Go back" writes nothing), not these words;
`create_print_button` finds the field by its label "Save to".
