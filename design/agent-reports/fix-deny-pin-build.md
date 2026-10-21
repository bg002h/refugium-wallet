# fix-deny-pin build: STOP (new advisories)

- Worktree: /scratch/code/shibboleth/rw-fix-deny-pin, branch fix/deny-pin from origin/main 448f9a3.
- Old rev: ef6173cbc5c50ec8166f9a5b28f07834144373ee (2026-10-03). Only written in scripts/deny.sh:14 (other hits are historical reports/FOLLOWUPS).
- New rev: e6f94f3760d5e6c54c1b05f204002263bc025524 (rustsec/advisory-db `main` HEAD), commit date 2026-10-20T21:24:19+02:00.
- Edit applied to scripts/deny.sh only; NOT committed, NOT pushed, NO PR.

## Command run
`nix --extra-experimental-features 'nix-command flakes' develop .# -c bash scripts/deny.sh` -> exit 1, "advisories FAILED, bans ok, sources ok".
`--self-test` not run (the plain check already failed). deny.toml untouched.

## New advisories failing (all "unmaintained", no safe upgrade; announcement https://github.com/z-galaxy/zbus/issues/2043)
- RUSTSEC-2026-0371: zbus_names 4.3.4 (merged into zbus >= 6.0.0 as `names`)
- RUSTSEC-2026-0370: zvariant 5.15.0
- RUSTSEC-2026-0372: zvariant_derive 5.15.0
All reach the tree via accesskit_unix / atspi-common / zbus 5.19.0 (slint 1.18.1 accessibility stack, i-slint-backend-winit). Only these 3 errors; no others.

## Decision needed
Add ignore entries (like the existing RUSTSEC-2026-0192 one) in deny.toml with reasons, or an intermediate pin that predates these advisories (not checked). Old pin expires 2026-11-02.

PR number: none.

## Ruling A applied

Brian's ruling A of 2026-10-21: add deny.toml ignores for the three new "unmaintained" advisories, written like the RUSTSEC-2026-0192 entry. Added RUSTSEC-2026-0370, -0371, -0372 plus one comment block after the -0192 entry. Nothing else in deny.toml changed. The STOP above is resolved.

Policy job commands (from .github/workflows/ci.yml `policy`), each run as `nix --extra-experimental-features 'nix-command flakes' develop .# -c <cmd>`, output captured once to a file:

| Command | Exit |
| --- | --- |
| `bash scripts/deny.sh --self-test` | 0 |
| `bash scripts/deny.sh` (not in the workflow's policy job; run to prove the new ignores clear the failure) | 0 |
| `bash scripts/codec-check.sh` | 0 |
| `bash scripts/codec-check.sh --self-test` | 0 |
| `bash scripts/check-unwrap-deny.sh` | 0 |

The `scripts/ci-fetch.sh` step was not run (dependencies already fetched in the worktree). Result: all pass.
