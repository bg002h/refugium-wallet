**⚠ STOP before RED: P1b names are missing (plan "STOP and report", third bullet: a stub cannot be written because an item's signature is not in "Names").**

Done: `git merge origin/main` (a7fbb7ed S5) as its own commit 008daa7, clean, no conflict; pushed.

The STOP. The 31 P1b rows (`save_file.rs`) call the Save dialog model, the Open dialog model, the save line, the autosave state and `close_question`. "Names" fixes only: module `saveload::model` (described as "Save and Open dialog models, save line, autosave state, close question"), the function `saveload::model::close_question` (no signature), and `CreateModel::{to_draft,from_draft,has_input}` (no signature). No type names, constructors, methods, field names or return types exist for:
- the Save dialog model (path and password fields, Save-enabled reason T4, check order T5/T6b/T6/T11/T17, submit result),
- the Open dialog model (T9..T14, T18..T20, submit result),
- the save line (a type or enum for T1 / none / T2 / failure / T20),
- the autosave state (due set, mark-due, begin/finish save, failed write),
- the open-file state that `close_question` and `slp1_close_releases_lock` read,
- the `close_question` inputs and return type (none / `create::CLOSE_QUESTION` / T15 / T16),
- how the models take `SaveServices` (also unnamed as a struct: fields and constructor), and how `to_draft` returns the draft (String? `serde_json::Value`? bytes?).
`grep` of the spec, plan and all architect/plan reports finds no further signature. Writing the RED stubs would mean choosing these names, which the brief and D-2 forbid.

Needed from the architect: a Names addendum listing each type, constructor, method and return type above (or a ruling that the implementer chooses them and the rows follow).

No RED commit, no GREEN, no CI run. Tree clean except this report (uncommitted).

Secret-handling follow-ups: none found.

Counts: 1 Critical-class STOP, 0 Important, 0 other.
