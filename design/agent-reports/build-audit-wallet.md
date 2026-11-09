# Build report: script audit #7, #9 (refugium-wallet PR #91)

Written by the controller from the builder's commits and logs: the Sonnet builder finished CI but did not write
this report (it lost track after compaction).

- #7 9d8cab4: deletes 19 historic walk2/d23/d24 plan and spec tools (8938 lines); lockstep ci/run-decision.sh,
  scripts/README.md rows, and a `.github/workflows/ci.yml` change (path re-include lists), stated in the PR body.
  plan-w14s2-s4-gate.sh kept.
- #7 b55b190: FOLLOWUPS entry for the menu_records recompute (owner "next tooling PR").
- #9 f804262: scripts/spec-gates.sh runs the standing spec gates; plan-saveload-gate.sh calls it; README row.
- RED (/scratch/cache/build-audit-wallet-red.out): with s5's gate made to fail in a scratch env,
  `spec-gates: 3 failed: s5-spec-gate preset-spec-gate spec-saveload-gate`, exit 1.
- GREEN (/scratch/cache/build-audit-wallet-green.out): `spec-gates: 2 failed: preset-spec-gate spec-saveload-gate`.
  Those two already fail on main until Preset #87 and save/load #86 land (PR body note); s4, s5, s6 pass
  (logs -s4/-s5/-s6.out, 0 failures each).
- CI on f804262 (/scratch/cache/build-audit-wallet-checks.out): deny/codec/unwrap, linux, real windows, regtest,
  run decision pass; windows-gnu skipped.

C 0 / I 0 / STOP 0 (builder raised none; review pending)
