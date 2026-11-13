# Fold: FIX xr create entry shapes, round s1

Commits: RED 4053195, GREEN b4fd47d, FOLLOWUPS f3636be.

- RED: xr_s7_preset_draft_ticks_stay_with_the_preset fails at the old head (left ['F'], right []).
- GREEN: mod.rs fix, spec S1 edit, FIX document edits (N-2 approval wording), gate update.
- On the gate's RED tree the new row fails on its earlier "the Preset tick loads" assertion
  (base loses the Preset tick across the load); FIX counts updated: nine rows, eight RED on base.
- FOLLOWUPS: M-2 and N-1 appended.
- BASE used: b45fdf860814da18600932198a366c7611c626f3 (from the brief).

Gate results (logs in /scratch/cache/fold-xr-create-entry-s1/):
- all: RESULT 0 failures; GREEN nine rows 9 passed; workspace nextest 1070 passed, 16 skipped;
  crates/ diff against the proof tree empty.
- self-test: RESULT 1 failure, the designed one (PB2 plant survives without the nothing-left assertion).
- xvfb: 9 passed.
- regtest: Core 31.1.0 17 of 17; Core 26.0.0 3 of 3.

Counts: 0 Critical, 0 Important.
