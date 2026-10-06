# GUI-M1 R4: independent adversarial re-check of `mr-gui` (refugium-wallet PR 15) after the R3 fold and the CI commits

**Worktree:** `/home/claude/wt/r4` at `4b62ab1` (detached). I reviewed the diff `04b3c72..4b62ab1` in full:
- `a867614`, the R3-I1 fold;
- `5f3c1af` and `df426c6`, `launcher_windows.rs` and the Windows CI step;
- `3e8e2be`, the G-13 EXIT trap and the Linux pre-steps.

I did not edit the checkout. The probe tests ran in a throwaway copy, which is now deleted, and so is the target dir.

**Counts: 0 Critical / 0 Important / 4 Minor / 4 Nit**

- **R3-I1 is fixed.** No forward route passes a standing refusal, and no test assertion was removed or relaxed.
- The Minors are:
  - the stand-in A9 now prices a consent given on the current, furthest step as if it were a change to an earlier step (M1);
  - two CI robustness gaps (M2, M3);
  - G-13 failure forensics and exit-code handling in the new trap (M4).

## Checks run (each once, captured to `/home/claude/reviews/r4logs/`)

| Check | Result |
|---|---|
| `cargo fmt --all --check` | rc 0 |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | rc 0, 0 warnings |
| `cargo nextest run --locked --workspace --all-targets --no-fail-fast` | **168 run, 168 passed, 4 skipped** (the Xvfb ignores). Matches the fold's count. |
| `bash scripts/check-unwrap-deny.sh` | rc 0: static checks pass, both planted unwraps fail clippy, the unplanted tree passes |
| `nix develop .# -c cargo clippy … --target x86_64-pc-windows-gnu -- -D warnings` | See the note below. **rc 0, 0 warnings** with `path:/home/claude/wt/r4#` |
| Probe tests (scratch copy, 5 tests) | All behaved as described below |

**Note on the Windows clippy run.** With `.#` it failed before building: `getting Git object 'fa950e…': object not found`. That is libgit2 reading a linked worktree (`.git` is a `gitdir:` file), an environment issue and not a repo finding; R3 used `path:` for the same reason. The first `path:` attempt hit ENOSPC because the Linux `target/` held 17 GB. I deleted it and re-ran once, and it passed.

Not run here: the native Windows job and G-13 (no Windows host; G-13 takes about 1.5 h).

---

## 1. R3-I1: verified fixed

The machine now reads the reach in three places, all from A9's answer through `take_reach` (`machine.rs:446`):
- `apply`, the change path, which a consent and a withdrawal now also take through `ask`, `:417`;
- `proceed`, when `entered` answers a draft (`:334-337`);
- `new`.

Every forward move is checked as well:
- `continue_verdict` (`:247`): the current step's `pass_verdict`, then `earlier_refusal` over every step before it.
- `can_visit` and `go_to` (`:359`, `:369`): `forward_verdict` checks `earlier_refusal(current)` and then `pass_verdict` for every step in `current..to`.

Together these cover every step below the target, so no forward move can skip a refused step.

**Routes tried, each refused:**

| Route | Evidence |
|---|---|
| Rail click | Slint `RailStep` acts only when `visitable`, which is `can_visit`. The fold's screen test also calls `invoke_go_to(3)` directly; the model refuses. |
| Keyboard | Space and Return on a `RailStep` or button call the same callbacks, gated on `visitable`/`enabled`, and the model re-checks. `wizard_keyboard` passes. |
| Continue | `proceed` re-runs `continue_verdict`. |
| Back | `back` → `go_to(prev)`. Backward moves are always open, which is correct. |
| `Resolution::ReturnTo(step)` | → `go_to`, so a forward ReturnTo is checked too. |
| Resume past a refusal | `the_rail_and_continue_never_pass_a_standing_refusal`, plus my probe. Reach 6 with a refusal on step 2: from step 1 and from step 2, every `can_visit`/`go_to` to steps 3-9 is refused, and Continue from step 2 is refused. |
| Consent → withdraw on a revisited step, with an A9 that **keeps the reach** (a plausible real A9 saying "later steps unaffected"; my `KeepsReach` probe) | `furthest` stays at 6, yet `go_to(3/4/6)` returns `Blocked` and `can_visit` is false. This holds both from step 2 and after Back to step 1. The defence in depth works without relying on A9 lowering the reach. |
| Withdraw after engraving | `a_withdrawal_after_engraving_shows_its_plate_cost`: the change waits as pending; while it waits, `idle()` blocks the rail and Continue; cancel restores. |
| Step-entered answer | `the_reach_after_entering_a_step_is_a9s` |
| Several refusals across steps | `earlier_refusal` reports the first standing one, and `pass_verdict` reports the count for the current step. |
| While a change is pending | Everything is refused by `idle()`, and `continue_verdict` reads "Answer the confirmation above first." |

**Navigation decides no rule of its own.**
- `pass_verdict` and `earlier_refusal` read only `refusals`, `action_verdict` and `entry` from A9's last draft.
- The only new policy is "forward never passes a refusal A9 still reports". That is the same thing Continue already enforced one step at a time, not a new rule about content.

**The trait change loses no behaviour.**
- `SafetyModel::consent` and `withdraw` became `Edit::Consent(i)` and `Edit::Withdraw(i)` in `change`.
- The stand-in moves the refusal and consent exactly as the removed methods did (`fixtures/wizard.rs:938-959`, identical bodies).
- `ScriptedA9` (`wizard_model.rs:198-218`):
  - Consent still answers the "seeds A and C have 12 words" refusal and leaves the reach and plates alone, as before.
  - Withdraw still returns the draft unchanged.
  - `a_consent_is_a9s_answer_and_can_expose_another_refusal` is unchanged.
- The old assertions in the test diff are kept as they were. `launcher_windows.rs` changes only `code` → `Some(code)`, which is strictly stronger since a timeout now fails the test.

One deliberate change in the stand-in: a consent on a revisited step now reduces the reach to that step ("the plan runs again"). Before, it kept the reach. This is A9's answer and consistent with `REVISITING`'s "unless you change this one", so it is not a finding.

## 2. Findings

### Minor

#### R4-M1. The stand-in charges a consent given on the current, furthest step (or a withdrawal there) as a change to an earlier step after engraving: card plates are unmarked and the resume note is dropped
`crates/refugium-view/src/fixtures/wizard.rs:907-931` (`StandInA9::change`) and `machine.rs:537-563` (`resolve`/`withdraw` → `ask`).

**What happens.** The fold routes *every* consent and withdrawal through `change`, not only those on a revisited step. `StandInA9::change` prices any edit with `sample_consequence(draft, step)`, which is `Some` whenever any card plate is started. It also sets `resume_at = None` and `reached = step`.

**Reproduced** (probe test, scratch copy). The setup: `fx::resumed_draft()` (at step 6, furthest step 6, card copy 1 completed and copy 2 started), plus a consentable refusal on step 6, in Advanced. Then `resolve(0)`:
- It goes to `Pending::Edit` titled "CHANGE AFTER ENGRAVING", with `plates_to_destroy: ["mr1 card, copy 1", "mr1 card, copy 2"]` and a registration to delete.
- Confirming clears `started`/`completed` on **both** card copies, including the copy already marked "engraving completed".
- A second probe with no plates showed `resume_note()` going from `Some` to `None` after the consent.

**Failure scenario.**
1. A9 or M0b reports a consentable refusal at step 6, 7 or 8 (a later-step guardrail).
2. The user is shown a plate-destruction dialog for consenting on the step they are on, which §8.2 does not describe ("a change after the first plate is engraved" means a change of an earlier step).
3. If they confirm, the stand-in unmarks completed plates. The next start's §10.3 guidance (U3) then reports them as unfinished.

Today no fixture has such a refusal, so nothing in the shipped M1 screens reaches it. But the stand-in is the model the real A9 will be shaped after, and the fold's own report frames the cost as applying to "a consent on a revisited step".

**Fix.**
- In `StandInA9::change`, when the step being changed is the furthest step (`step >= draft.reached.unwrap_or(step)`) and the edit is `Consent`/`Withdraw`, answer `consequence: None` and keep `reached` and `resume_at`.
- Add a model test: a consent on the furthest step after engraving applies at once and keeps plates, reach and resume note.
- Optionally, add a sentence to `SafetyModel::change`'s doc saying that an edit on the furthest step reached is not a change of an earlier step.

#### R4-M2. The Windows "stop leftovers" step depends on an undocumented runner `CARGO_TARGET_DIR`, runs after checkout, and can fail on a race
`.github/workflows/ci.yml:122-136`.

1. **It can silently do nothing.** `CARGO_TARGET_DIR` is set nowhere in the workflow (I grepped the repo), and the header's "Self-hosted … prerequisites" list does not mention it. If the runner does not export it, the step prints "nothing to stop" and passes. The locked `mr-gui.exe` under the workspace's `target\` is then never stopped.
2. **It runs after checkout.** If the target dir is the workspace's `target\`, `actions/checkout`'s clean (`git clean -ffdx`, then recreating the repo) would hit the locked file before this step runs. The Linux pre-steps were placed before checkout for exactly this reason.
3. **It can fail on a race.** GitHub's `pwsh` wrapper sets `$ErrorActionPreference = 'stop'`. A process that exits between `Get-Process` and `Stop-Process`, or one it may not stop, makes `Stop-Process` throw, and the step fails the job.

The path filter itself is sound: `GetFullPath`, a trailing `\` (so `target2\` does not match), and an ordinal-ignore-case prefix. There is no traversal, and other users' processes have a null `Path` and are skipped. It would stop another runner's tests only if two runners share one `CARGO_TARGET_DIR`; worth one line in the prerequisites.

**Fix.**
- Fall back to `Join-Path $env:GITHUB_WORKSPACE 'target'` when the variable is unset.
- Move the step before `actions/checkout`.
- Use `Stop-Process -Id … -Force -ErrorAction SilentlyContinue`, then a short `Wait-Process -Timeout` so the image is unlocked before the build.
- List `CARGO_TARGET_DIR` (one per runner) in the header's runner prerequisites.

#### R4-M3. A message box that appears after 30 s is never read or closed, so a slow but correct run fails (R3-M5 only half folded)
`crates/mr-gui/tests/launcher_windows.rs:403-440`.

**What happens.** The box is polled only during `BOX_WAIT_MS`. After that, the code just waits `EXIT_WAIT_MS` for the launcher. If the box appears at, say, 31 s (R3-M5's scenario: femtovg using its full 20 s frame budget on a runner without a GPU, then the software child starting under Defender), the launcher blocks on a box nobody closes. Then:
- the exit wait times out;
- `TerminateJobObject` kills the tree;
- the test fails with the `note` ("did not exit … box shown: None").

The hang is fixed and the failure is informative, but this is now a false red where R3 suggested a pass.

**Fix.** Use one loop with one overall deadline (for example 90 s). Poll for the box until it is read or the process exits; once it is read, wait for the exit within the remaining time. Optionally add a nextest `slow-timeout` with `terminate-after` for this binary as a backstop.

The rest of the job-object code is sound:
- `CREATE_SUSPENDED`, then `AssignProcessToJobObject` before `ResumeThread`, so the launcher's child is in the job too.
- A nested job under nextest's own Windows job is fine on Windows 8 and later, since the new job is empty and has no UI limits.
- The job is kill-on-close, and `TerminateJobObject` runs on every path that returns.
- Handles are closed once. The only leaks are on panic paths (`CreateProcessW`/`Assign` failure), where the process ends anyway and the job closes, so harmless.
- Dropping `IsWindowVisible` as the readiness test is safe. The box is matched by owner pid, and `MessageBoxW`'s static text exists only once the dialog is built, so "caption and text present" cannot read a partial box.

G-5a is still fully asserted:
- `CRASH_HEADLINE` and never `START_FAILURE_HEADLINE`, in both boxes;
- the console shows "refugium: panic at", "child ended: AfterFrame" and the headline, and no sentinel;
- nothing is written in either sandbox;
- exit codes are 1, 1 and 0;
- the clean run shows no box.

#### R4-M4. The G-13 EXIT trap discards failure evidence, and under `set -e` it can skip a wipe and replace the exit code
`scripts/g13-repro.sh:120-121`.

1. **Evidence.** The stores are now wiped on **every** exit, including "NOT reproducible" (`:216`). The `g13` devShell has no `diffoscope` (checked in `flake.nix`), so in CI the only evidence left is `built.diff`, which holds NAR hashes. The differing outputs themselves, the one thing needed to diagnose, are gone. Before this change they stayed on the runner. The header (`:54-55`, "deleted at the end unless G13_KEEP=1") is now inaccurate.
2. **Errexit in the trap.** The script runs under `set -euo pipefail`, and errexit applies inside the trap. I checked this in bash:
   - `trap "false" EXIT; exit 3` exits 1;
   - `trap "false; echo after" EXIT; exit 0` exits 1 and never prints "after".

   In `wipe`, `chmod -R u+w` is the last command of an `&&` list, so errexit applies to it. If it fails (for example on a file not owned by the runner), the trap aborts before `rm -rf` and before the second `wipe`, and the script's exit status becomes 1. A failing `rm` does the same. A successful run would then report failure with stores left behind. The Linux pre-step backstops the leftover stores, and no failure is masked as success.

   It does **not** delete what the artifact upload needs: the logs, `*.txt`, `built.*` and `SHA256SUMS` are outside the stores.

**Fix.**
- Make the trap `trap 'rc=$?; set +e; [ "${G13_KEEP:-0}" = 1 ] || { wipe "$storeA"; wipe "$rootB"; }; exit $rc' EXIT`.
- On the not-reproducible path, before exiting, copy the differing outputs to a writable `$work/diff/` (`cp -r --no-preserve=mode`) and add them to the artifact, or add `diffoscope` to the `g13` shell.
- Update the header comment.

### Nits

- **R4-N1.** `EARLIER_REFUSAL` (`texts.rs:134`) renders as "Step II, People and roles, has a refusal standing: …". It uses a Roman numeral, while this reason is also Continue's `accessible-description`. R2-B N3 switched spoken step numbers to Arabic (`STEP_SPOKEN`, "as the rail says it"). Use `step.number()` here. Correctly, it is listed in `COMPOSED`, not `SPEC`, and `composed_texts_are_not_claimed_as_the_specs` covers it.
- **R4-N2.** The same doc comment says the text is "the rail's" reason too, but the rail never shows a reason. In the defence-in-depth case (a reached step behind a refusal), the rail item turns into plain text reading "reached" or "done", with no reason why it cannot be clicked (`parts.slint:251-298`). Either append the `forward_verdict` reason to the spoken label and tooltip, or drop "and the rail's" from the doc.
- **R4-N3.** `trap 'exit 130' INT TERM`: TERM conventionally exits 143. A TERM arriving during the EXIT trap's long `chmod -R`/`rm -rf` cuts the wipe short. That is acceptable, because the pre-step catches it.
- **R4-N4.** `launcher_windows.rs`: `ResumeThread`'s return value is not checked. A failure would show up as the 60 s timeout with an unhelpful note. Assert `!= u32::MAX`.

## 3. Other areas checked, no finding

- **Plate-cost confirmation flow.**
  - A consent or withdrawal with a consequence waits in `Pending::Edit` with `preset: None`.
  - The dialog (`mr-gui/src/wizard.rs:400-419`) shows A9's items, with "Keep everything" as the primary button.
  - `cancel` restores the draft and the reach.
  - `confirm` applies A9's marks.
  - `can_withdraw` mirrors `withdraw`'s `draft_only`.
- **Live and finished setups.** `draft_only` refuses consent and withdraw on a live setup (UI §8.2 read-only). `earlier_refusal` also guards Finish at step 9.
- **The YAML Linux pre-steps.**
  - They run before checkout in `$GITHUB_WORKSPACE`, on a fixed relative path `target/g13`, and interpolate no input.
  - GNU `chmod -R` does not follow symlinks while traversing, and `rm -rf` does not follow them either, so nothing outside `target/g13` is touched.
  - `if: inputs.runners != 'github'` is true on push and pull-request events (the input is empty), matching the `runs-on` expression.
- **The EXIT trap and subshells.** It does not fire in subshells (`( … )`, `$( … )`, process substitution; checked), so the stores are not wiped part-way through a run.
- **The design documents.**
  - UI §8.1's "a disabled Continue always shows its reason in text" holds: `EARLIER_REFUSAL` quotes the refusal.
  - §8.2's "every step can be revisited" holds: Back is never blocked.
  - Plan A9 owns the §8.1 gates. The machine only reads them.
