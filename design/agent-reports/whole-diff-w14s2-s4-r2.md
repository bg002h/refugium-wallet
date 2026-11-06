**⚠ 1 Important.**

# Whole-diff W14S2 S4, round 2 (scoped to `9aa25ae..f0e2467`), reviewer Sonnet medium

Fold accounting: I-1 below comes from the fix commit (f0e2467, Sonnet implementer medium; ruling Opus analyst medium, choices-15 Q3 explicitly left Part 2 row-less and did not consider the Mint click path). The M/N items also come from it.

## Checks
- (a) `CreateModel::new` reads `SystemTime`; `refresh` (create_round.rs:1542) calls `set_now(SystemClock.now())`, both Unix seconds. OK.
- (c) Mint reason is `refuges_gate()` text, i.e. the existing S4-6 item text, via `Gate::off(i.text)`; path_line returns the same `r`. Matches the ruling. OK.
- (d) `date_refusal_gate` returns None unless `Entry::BuildMyOwn`; presets untouched. `begin_consent` and `begin_mint` both go through `mint_gate`. `consent_offers` also. OK.
- (e) Planted mutant `now: 0` in `new()` (copy at /scratch/cache/whole-diff-w14s2-s4/r2/wt): `s4_model_reads_the_clock` FAIL (`left: None`, `right: Some("Enter a date ... after today ...")`), exit 100; `rv_refused_lock_dropped` passes (it sets the clock itself), as intended. Builder's other four mutants not re-run (settled).
- (b) Model level: with `now` current, no step-3-off state reaches `mr` through `begin_mint`, `begin_consent` or `path_call`. The hole is in what keeps `now` current, below.

## Findings

### I-1 (Important): Mint click does not refresh `now`; the gate judges the clock as of the last redraw
`crates/mr-gui/src/create_round.rs:579-587` (`start_mint`) calls `model.begin_consent`/`begin_mint` with no `set_now`. `now` is set only in `refresh` (1542), which runs on UI events and node changes; no timer exists (no `Timer::` in create_round.rs). Failure: the holder at step 3 enters Not before = tomorrow (accepted, `lo = today+1`), reaches step 5 (open_step refreshes), leaves the window idle across 00:00 UTC, then presses Mint. No refresh has run, so `refuges_gate()` still sees yesterday, passes, and `inputs()` captures the same stale `now` (mod.rs:2450). Mint goes to mr with a date that is already today 00:00, so the `after()` lock is satisfied at once: the heir path is spendable immediately, the "any time" outcome the fold is meant to prevent, only the window is narrower than before. For a Secondary heir the U9 tip check still guards it; for Primary heir/Multisig nothing does. Fails open on funds-safety, so not Minor.
Fix text: in `start_mint`, before `ctl.node.with(...)`, add

    model.set_now(SystemClock.now());

i.e.
```
        let model = &mut ctl.model;
        model.set_now(SystemClock.now());
        ctl.node.with(|n, _| match consent {
```
I applied this to a copy of f0e2467: `cargo check --locked -p mr-gui` finished clean. A row needs the clock seam already filed as `s4-build-choices15-refresh-clock-row`; extend that FOLLOWUPS line to name `start_mint` as a second `set_now` site its row must cover (mutant: delete either call). `start_path_call` needs no change: a stale call only affects display, and Mint is guarded.

### M-1 (Minor): `date_refusal_gate` is misnamed (architect's Nit, builder's call). It returns the whole step 3 gate. Rename `step3_gate_off`.
### M-2 (Minor): `rv_refused_lock_dropped` covers a Primary/Multisig Not before date only; the Secondary heir date (457-day) crossing named in the brief is not in a row, though it runs through the same `nb_refusal` items. Add a second assert block with `PathKind::SecondaryHeir`.
### N-1 (Nit): `s4_model_reads_the_clock` and `rv_refused_lock_dropped` hard-code "2026-10-10"/2020 dates; the first is time-independent until 2038, the second depends on fixture NOW only. Fine; no action.

C / I / M / N: 0 / 1 / 2 / 1
