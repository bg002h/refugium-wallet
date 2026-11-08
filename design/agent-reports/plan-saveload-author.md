**⚠ Three STOPs open (STOP-1 blocks P1d's landing and `green`, STOP-2 blocks P3, STOP-3 blocks P5). No Critical or Important finding. An architect rules.**

# Plan author report: GUI save/load v0

Plan `design/PLAN_gui_save_load_v0.md`, coverage `design/PLAN_gui_save_load_v0-coverage.tsv`, gate
`scripts/plan-saveload-gate.sh` with checker `scripts/plan-saveload-check.py`. Branch `plan/saveload-v0`,
based on origin/main 9565dc06. Seven phases as ten groups (P1a-P1d, P2-P7); phase 1 lands whole (D-1).

## STOPs (question, options, recommendation)

- **STOP-1, SL-18 item 4 (blocks P1d landing).** The spec names "the slowest supported machine" but no
  machine. (a) Name one reference machine and measure there; (b) keep 256 MiB / 3 passes / 1 lane and prove
  at least 1 s on the build host only. Recommend (a), freeze as P1d's last commit. Plan carries
  `KDF_FROZEN pending STOP-1`; `green` fails while it is pending.
- **STOP-2 (blocks P3).** An unknown item kind in the list; the zero-item file after the last draft is
  deleted; whether a Create draft's name follows its entry. Recommend: "Unknown item" row, Open disabled, no
  Delete; empty list with Go back only; the name is made once and does not follow.
- **STOP-3 (blocks P5).** A Mint while a Restore item is open; the header Save after T24's Not now. Recommend:
  Mint offers T24 as with no open file; header Save saves the finished setup as T24's Save does.
- SL-18 item 6 (draft JSON schema): the spec delegates it; decided as D-5/D-6 (not a STOP).

## Decisions D-1..D-14

In the plan's "STOP and report" section: D-1 phase 1 lands whole; D-2 names; D-3 row placement (view crate
unless it needs the running window); D-4 tests use the test KDF, only the ignored benchmark runs V0; D-5/D-6
draft keys and JSON; D-7 slot arithmetic; D-8 T13/T14; D-9 close-question order; D-10 Restore payloads;
D-11 zxcvbn pair at P7; D-12 errata by clause; D-13 crates pinned at build after `scripts/deny.sh`; D-14
residual writes.

## Gate output

- `static`: 22 ok, 0 failures (checker 8 sections, spec gate "cites 62, trace rows 52, errata 15,
  tests-that-change 6, stops left 0, build-impact slugs 9: 0 failures", its self-test, 12 red proofs of the
  checker each failing as expected).
- `build` on unmodified main (RED shown): `RESULT: 16 failure(s)`, e.g. `FAIL FILTER P1a lists 0 of 25`,
  `FAIL FILTER P7 lists 0 of 1`; the four CHANGE binaries list 1/1, 1/1, 1/1, 3/3.
- `bash ci/code-docs-check.sh`: ok (247 code files, 437 docs files, 32 listed as code);
  `bash ci/run-decision-test.sh`: 86 passed, 0 failed.
- Spec-gate pin: `SL_BASE_REV` added to `scripts/spec-saveload-gate.sh` (cites would shift as builds edit
  cited files); its `--self-test` still passes.

## Catalog row (coordinator/scripts/catalog/refugium-wallet.tsv)

    refugium-wallet	plan-saveload-gate.sh	scripts/plan-saveload-gate.sh	Gate of the GUI save/load v0 build plan: checker, spec gate, red proofs, FILTER/CHANGE name counts, per-group RED/GREEN runs, full CI list	FOLLOWUPS=design/FOLLOWUPS.md bash scripts/plan-saveload-gate.sh static|build|red <G>|green-group <G>|green

(Fields are tab-separated; the checker `plan-saveload-check.py` is its helper.)

## Not covered by the gate

Row expectations beyond QUOTE lines and the spec gate; wording (SL-19); layout, focus order, spoken text; the
fuzz crate's compile (nightly and network); xvfb, regtest and Windows CI jobs; mutation gate and planted
mutants; zxcvbn scores; the slowest-machine benchmark; toolkit manual and mnemonic-refugium; that a RED row
fails for the wrong implementation in its Catches cell.

## Defects found

- The unpinned spec gate goes red once any cited file is edited (fixed with `SL_BASE_REV`; spec unchanged).
- P1d's SPEC_ui edits shift the S4/S5/S6/Preset spec gates' cites; `green-group P1d` runs all four.
- Crypto vectors: RFC 9106 section 5.3 (Argon2id); draft-irtf-cfrg-xchacha-03 appendix A.1 (an IETF draft, not
  an RFC). No `argon2` or `chacha20poly1305` is in Cargo.lock today.

Counts: C 0, I 0, STOP 3, decisions 14, minors 0.
