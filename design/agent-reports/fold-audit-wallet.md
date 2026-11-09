# Fold: review-audit-wallet (PR 91, branch tooling/audit-wallet)

Brief: /scratch/code/shibboleth/refugium-coordinator/coordinator/briefs/fold-audit-wallet.md (transcription only).

## Done
- scripts/spec-gates.sh: usage line replaced; SL_BASE_REV pin and FOLLOWUPS_FILE guard inserted after `cd "$here/.."`. Each anchor matched exactly once.
- design/FOLLOWUPS.md: appended `audit-wallet-m1` (M-1) and `audit-wallet-n1` (N-1), tier tooling, deferred-minor, unfixed, owner "next tooling PR". M-2 not filed (coordinator's).
- Checks, captured in /scratch/cache/audit-wallet-fold/:
  - `bash ci/code-docs-check.sh` -> ok, rc 0
  - `bash scripts/spec-gates.sh` -> usage line, rc 2
  - `FOLLOWUPS_FILE=design/FOLLOWUPS.md bash scripts/spec-gates.sh` -> `spec-gates: 1 failed: preset-spec-gate`, rc 1
  - shellcheck: not installed, not run
- Fold commit f347b31 pushed to tooling/audit-wallet.
- PR 91 body: Note paragraph replaced with the brief's text; rest unchanged; still a draft.

## Judgement calls (for the controller to check)
- FOLLOWUPS entry Owed lines: the brief said to quote each finding's text but gave no exact wording. I used "fix as the finding states it: " followed by the verbatim finding text (M-1 heading and body; N-1 heading).
- Entries appended at end of design/FOLLOWUPS.md, using the file's existing `## slug` / Tier / Status / Owning phase / Source / Owed layout.
- The report commit is local only: the brief named no push for it.

Counts: 0 Critical, 0 Important, 0 Minor, 0 Nit.
