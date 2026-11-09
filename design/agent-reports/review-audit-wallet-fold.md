0C/0I/1M/0N

# Scoped re-review of audit-wallet fold f347b31 (diff bbe1b47..f347b31)

Verdict: I-1 is closed; no new defect found.

- Callers: grep of /scratch/code/shibboleth and /scratch/cache (excluding .git, target, briefs, agent-reports) finds one real caller, scripts/plan-saveload-gate.sh:143. That script already exports FOLLOWUPS_FILE (:36) and cds to the repo root (:26-27), so relative paths agree with spec-gates.sh's own cd. No CI or .github caller exists (ci/run-decision.sh only mentions spec-saveload-gate in comments). Unset FOLLOWUPS_FILE therefore fails closed with rc 2, before any gate runs.
- SL_BASE_REV: spec-gates.sh:15 and plan-saveload-gate.sh:33 carry the same sha 9565dc06a13cf1f9da5b21ab5122ffc4d93305b1. spec-saveload-gate.sh is the only gate that reads SL_BASE_REV; s4, s5, s6 and preset only mention FOLLOWUPS in comments.
- False PASS: none. The rc-2 check precedes the loop. Failing gates still count into `failed`. FOLLOWUPS_FILE pointing at a missing file is caught by spec-saveload-gate.sh:139-143 as an error.

## M-1 (Minor)
scripts/README.md:21 still gives usage `bash scripts/spec-gates.sh`, which now exits 2 with the usage line. Fix text: usage cell becomes `FOLLOWUPS_FILE=<the follow-ups file> bash scripts/spec-gates.sh`.

0C/0I/1M/0N
