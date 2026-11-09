architect saveload-kdf-cap: 1 answered; 0 prior rulings changed

# STOP: P1d step 4, `no passes up to 10 reach 1,000 ms` (plan L352)

## Answer
Raise the passes ceiling from 10 to 20. Memory, lanes, the 1,000 ms target, the load gate and the
printed KDF_FROZEN line stay as they are. No spec edit and no erratum are needed.

## Why
- The spec fixes the method and leaves the count open. §SL-2 (SPEC L91): "phase 1's build keeps the memory and
  raises the passes until one unlock of the release build takes at least 1 s on the reference
  machine". FOLLOWUPS item 4 (SPEC L614) says the same, and SL-E16 (SPEC L539) says it a third time. None of them names a cap.
  The "10" appears only in the plan (PLAN L352) and in the test (kdf_benchmark.rs:57, :90). Changing it
  does not go against frozen spec text, so the "ruling against frozen spec text gets its erratum" rule does not apply.
- Raising the memory or the lanes instead is rejected because §SL-2 says the build "keeps the memory". Lanes are not on the
  spec's list of things that change, and changing them would need a spec erratum, which the smaller answer avoids.
- Removing the cap is rejected because a regression (for example a debug build, or a broken KDF call) would then loop with no
  bound. A cap of 20 keeps the loop bounded and leaves room above the measured slope.
- Checked: `format::derive` is called only from `OpenFile::create` (file.rs:348) and `OpenFile::open`
  (file.rs:430). Autosave does not run the KDF again, so a roughly 1.05 s unlock does not affect the
  2 s autosave bound (sl1_autosave, SPEC L482; SL-E18 "saves under 1 s").

## Expected outcome on this machine (from /scratch/cache/p1d-bench-full.txt)
- The minimum-of-5 values for passes 3 to 10 are 322, 407, 534, 565, 670, 715, 797 and 884 ms. A least-squares fit (numpy polyfit, run
  here) gives **77.8 ms/pass** with an intercept of 106 ms. The slope is lower than the ~90-110 ms in the question, and (884-322)/7 = 80.3 agrees with the fit.
  The fit predicts 962 ms at passes 11, 1,039 ms at passes 12 and 1,662 ms at passes 20.
- Raw passes=10 unlocks: 896, 902, 900, 897, 884. Adding about 78-85 ms puts passes 11 at about 965-985 ms, which is below the target.
- **Expected: `KDF_FROZEN m_kib=262144 passes=12 lanes=1 ...; min of 5 ≈1,040-1,070 ms`.** Passes 11 can
  pass only if run-to-run noise exceeds about 2%. Either way the loop stops at 12 or earlier, well
  below 20. The extra runtime is about 7 unlocks per pass (create, warm-up and 5 timed): about 14 s on top of the
  37.75 s run.

## Exact fix texts
1. PLAN_gui_save_load_v0.md L352: replace
   `if 10 passes do not reach it, it fails printing `no passes up to 10 reach 1,000 ms` (STOP).`
   with
   `if 20 passes do not reach it, it fails printing `no passes up to 20 reach 1,000 ms` (STOP).`
   (Only these two numerals change. The rest of the step stays as written.)
2. crates/refugium-view/tests/kdf_benchmark.rs:
   - line 57: `for passes in 3..=10u32 {` becomes `for passes in 3..=20u32 {`
   - line 90: `panic!("no passes up to 10 reach 1,000 ms");` becomes `panic!("no passes up to 20 reach 1,000 ms");`
3. Spec/erratum: none (see Why). FOLLOWUPS `saveload-kdf-benchmark` still closes with the freeze commit
   as PLAN L353 states.

## Process
- The P1d implementer makes the two edits in one commit, citing this report. That commit is code, so it re-earns
  the build gate: clippy and nextest on the debug profile for the changed test file (the test is ignored, so the build check is that it compiles).
  It must not run the benchmark. It ends with `BENCH due <sha>`, and then the controller runs the release command
  from L352 again, unchanged. The freeze commit follows as L352 already says: format.rs `passes` is set to the printed
  value, and the KDF_FROZEN line replaces `KDF_FROZEN pending`.
- No fold of the spec is needed. The plan edit is a one-numeral fold and the plan's own gate covers it.

Counts: 0 Critical, 0 Important, 0 Minor, 0 Nit; 1 answered; 0 prior rulings changed.
