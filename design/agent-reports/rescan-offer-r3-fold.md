# Rescan offer: fold of whole-diff r3 (I1, and the deferred Minors filed)

Implementer: Sonnet, high. Branch `fix/rescan-offer`, base head 54675c6, fold commit **dce178a**.
Review: `design/agent-reports/whole-diff-rescan-offer-r3.md`. Product code unchanged.

## I1: platform error text

`crates/refugium-view/tests/rescan_offer.rs`, `fn block`, `Block::FolderIsFile`: the expected
reason was the literal "Not a directory (os error 20)" (Linux only). It is now
`fs::create_dir_all(folder).unwrap_err().to_string()`, run after the file is written where the
config folder should be. That is the first operation `FileRecords::set` performs (its
`create_dir_all(dir).map_err(|e| e.to_string())`), so the text is the one the product shows on
Linux, macOS and Windows. The case still runs on every platform. (The brief named
`crates/mr-gui/tests/`; the file is in `crates/refugium-view/tests/`.)

I could not run Windows tests locally. Verified locally: the row on Linux, and clippy for
x86_64-pc-windows-gnu (clippy-win). The Windows nextest job is only checked by PR CI, which I did
not wait for.

## FOLLOWUPS

New entry `rescan-offer-review-deferred-minors` (deferred-minor, ownerless): r1 M1, M4, N2; r2 M2,
N1, N2; r3 M1-M4, N1; and the r2 fold's over-long `again_gate` doc-comment line (fmt and clippy
are green and do not check comment width, so it is filed, not fixed). Moot items are named.

## Gate (tree of dce178a; logs `/scratch/code/shibboleth/rw-fix-rescan-offer-logs/gate-r3/`, script `gate-r3.sh`)

```
fmt exit=0 (4s)
nextest exit=0 (172s)
doc exit=0 (6s)
clippy exit=0 (46s)
clippy-win exit=0 (38s)
deny exit=0 (2s)
codec exit=0 (0s)
codec-self exit=0 (1s)
unwrap exit=0 (100s)
xvfb exit=0 (40s)
regtest31 exit=0 (16s)
regtest26 exit=0 (7s)
regtest-clippy exit=0 (1s)
tree exit=0 (1s)
toml exit=0 (0s)
rows exit=0 (74s)
regtest-rows exit=0 (10s)
done
nextest:      527 tests run: 527 passed, 5 skipped
xvfb:         5 tests run: 5 passed
regtest:      Core 310100: 16 of 16 rows passed; Core 260000: 3 of 3 rows passed
rows:         17 tests run: 17 passed
regtest-rows: 3 tests run: 3 passed (Core 31.1)
```
