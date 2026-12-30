# FIX_rw_handback_folder_windows: a folder chosen as the hand-back says "not a regular file" on Windows too

- Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-08.
- Track: small fix. It touches only refugium-wallet (refugium-view). No new holder text, no spec or TRACE change.
- Base: refugium-wallet `main` at `35c64c64` ("FOLLOWUPS: rw#264 closures, ..."). Line numbers below are from that commit.
- Source: nightly `ci.yml` run 47999585876 on `35c64c64`, job `windows (nextest; x86_64-pc-windows-gnu)`: 2356 tests run, 2355
  passed, 1 failed, `refugium-view::w2_sitting cx1205_rwa3_handback_cap_edge`, case (3) "a folder" (tests/w2_sitting.rs:4954-4966).

## 0. The defect

The failing assertion (from `gh run view -R bg002h/refugium-wallet 47999585876 --log-failed`):

    left: Refused("The hand-back C:\...\w2-sitting-test-10500-1\a-folder could not be read (Access is denied. (os error 5)). If the sitting has not finished, finish it first.")

The right side is the same text with `not a regular file` in place of `Access is denied. (os error 5)`.

Cause (checked in the code). `read_regular_bounded` (crates/refugium-view/src/create/sitting.rs:2114-2135) opens the path first
(`OpenOptions::new().read(true)`, plus `O_NOFOLLOW | O_NONBLOCK` on Unix only) and checks `f.metadata()?.is_file()` after the open.
On Windows, Rust's `File::open` does not pass `FILE_FLAG_BACKUP_SEMANTICS`, and `CreateFileW` on a folder without that flag fails
with `ERROR_ACCESS_DENIED` (os error 5). The `?` on the open returns that error before the regular-file check runs, so the holder
sees "Access is denied" for a folder. On Linux and macOS the open of a folder succeeds and the check names it.

Correction to the routing note: the test did not arrive with fix/secmn-rw-5-1206. Row `cx1205_rwa3_handback_cap_edge` came with
47167e2d (cx1205, an ancestor of 848edfc6b), when the read was `read_capped` checking `std::fs::metadata(path)` BEFORE any open
(`git show 848edfc6b:crates/refugium-view/src/create/sitting.rs`, lines 1881-1893; FIX_cx1205_rw_create.md D6 decided that order
"so a folder gets the same text on every platform, whatever an open of a folder does there"). The regression is d3863349
("Authorize offline wallet finalization ...", PR #257 feature/codex-preset-sitting-1206, merged as c25d96e8 inside
848edfc6b..35c64c64): it changed `read_capped` to open with `O_NONBLOCK` and check the opened file. Commit 72a6494c then extracted
`read_regular_bounded`. That order keeps the FIFO case on Unix but loses the folder case on Windows.

## 1. Decisions (binding on the build)

| # | point | decision | why |
|---|---|---|---|
| D1 | Behaviour | A folder (or any other path whose opened handle is not a regular file) chosen or found where a bounded read expects a file gives the reason `not a regular file` on every OS. For the hand-back this is W2-HB-01 with `<os error>` = `not a regular file`, the ruled text (FIX_cx1205_rw_create.md D7). No new text, no text change. | The brief's ruling. |
| D2 | Mechanism | Keep the open-then-check order of `read_regular_bounded` (it is what keeps a Unix FIFO from blocking, and it checks the handle actually read, not the path). On Windows only, add `FILE_FLAG_BACKUP_SEMANTICS` to the open's flags, so a folder opens and the existing `is_file()` check refuses it with `not a regular file`. No pre-open `metadata` check is restored. | One open, no check-then-open race; Unix code is unchanged byte for byte. `FILE_FLAG_BACKUP_SEMANTICS` is the documented flag for opening a directory handle (`CreateFileW`); std's own `fs::metadata` opens with it. It bypasses file security only when the process token has `SeBackupPrivilege` enabled. Refugium Wallet does not enable it, but can inherit it enabled from its parent. Hand-back safety must not depend on an ACL denying this read. |
| D3 | The constant | `windows_sys::Win32::Storage::FileSystem::FILE_FLAG_BACKUP_SEMANTICS` (windows-sys 0.52, value `33554432u32` = 0x0200_0000). refugium-view already depends on `windows-sys = 0.52` with feature `Win32_Storage_FileSystem` under `[target.'cfg(windows)'.dependencies]` (crates/refugium-view/Cargo.toml:75-85). No Cargo.toml or Cargo.lock change. | No new crate, no new feature. |
| D4 | Sibling: `publish_identical` (create/sitting/offline.rs:106-140) | Same change. It opens an existing file at the plan or hand-back path with the same Unix flags and then checks `md.is_file()`; on Linux a folder there gives `A conflicting file exists at <path>.`; on Windows the open would fail first with "Access is denied". The same Windows flag makes the existing check refuse it with the existing text. | Same platform gap, same one-line cure. (Not run on Windows by this author: the `persist_noclobber` step before it, `MoveFileExW` with no replace flag (tempfile 3.27.0 `src/file/imp/windows.rs:103-109`), must report AlreadyExists for a folder target for this open to be reached; if it reports something else, that error text shows, as today. Row gap: FOLLOWUPS line F1.) |
| D5 | Callers of `read_regular_bounded` that change through D2 with no edit of their own | `read_capped` (sitting.rs:2109), used by the hand-back read (sitting.rs:1226, W2-HB-01), the offline result read (sitting.rs:1206, its `<os error>` string) and the identical-file check before finalization (sitting.rs:1054, W2-X-04); `read_closing_result` (create/phone.rs:716, W2-C-03 with `<os error>`); `read_backup_progress` (create/backups.rs:132, any error is a silent `false`, no text). Each now names a folder `not a regular file` on Windows, as on Unix today. | Same helper. |
| D6 | Bounded reads with NO platform gap (unchanged) | `read_creator_check` (sitting.rs:896-925, the `creator-check.json` read): any open error or non-file is a silent `false`, same on every OS. `saveload/file.rs` SL-E40 `is_held` (file.rs:124-126): `fs::metadata(path)?.is_file()` BEFORE any open, so a folder is `Ok(false)` everywhere; `hold` (file.rs:113-114) opens only the open save file, which SL-E20's `is_regular_file` already vetted; `StdOps::read` (file.rs:478-479) is `fs::read`, reached only after that vetting. `restore/lock_diag.rs` `read_holder` (lock_diag.rs:203-214): any failure is "unknown holder", same everywhere. mr-gui `restore_round/public_scan.rs` `read_kit` (:34-52): `metadata` before the open, its own texts, same everywhere. `bin/mr-finalize-sitting.rs` reads stdin only. | Grepped `read_regular_bounded`, `.take(` and `is_file()` over `crates/*/src`. |

## 2. The code change (exact)

C1. crates/refugium-view/src/create/sitting.rs, in `read_regular_bounded`, between the `#[cfg(unix)]` block that ends with
`options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);` / `}` (lines 2118-2122) and `let f = options.open(path)?;`
(line 2123), insert:

    // A folder opens only with backup semantics on Windows; without it the open fails with
    // "Access is denied" before the regular-file check below can name it.
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(windows_sys::Win32::Storage::FileSystem::FILE_FLAG_BACKUP_SEMANTICS);
    }

C2. crates/refugium-view/src/create/sitting/offline.rs, in `publish_identical`, between the `#[cfg(unix)]` block that ends with
`opts.custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW);` / `}` (lines 119-123) and
`let f = opts.open(path).map_err(|e| e.to_string())?;` (line 124), insert:

    // As in `read_regular_bounded`: a folder opens on Windows only with backup semantics.
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        opts.custom_flags(windows_sys::Win32::Storage::FileSystem::FILE_FLAG_BACKUP_SEMANTICS);
    }

Nothing else changes: no test, no spec, no TRACE, no text, no Cargo file. The author applied C1 and C2 to this base, ran rows R2-R4
below (all as stated), and reverted them; the patch is 13 added lines in 2 files (`git diff --stat`).

## 3. Rows

The behaviour differs only on Windows, so the RED is the Windows job; no Linux row can fail before the fix.

| Row | Where | Command | Before the fix | After the fix |
|---|---|---|---|---|
| R1 `cx1205_rwa3_handback_cap_edge` (existing, unchanged) | CI `windows` job | RED: `gh run view -R bg002h/refugium-wallet 47999585876 --log-failed \| grep -e 'left:' -e 'Summary'` (run on `35c64c64`; the builder first checks `git -C <wt> diff --stat 35c64c64 HEAD -- crates Cargo.toml Cargo.lock` prints nothing, so that run is this branch's code). GREEN: after the GREEN commit is pushed, `gh workflow run ci.yml -R bg002h/refugium-wallet --ref fix/rw-win-handback-dir-1208 -f runners=self-hosted -f full=true`, then `gh run list -R bg002h/refugium-wallet --workflow ci.yml --branch fix/rw-win-handback-dir-1208 --event workflow_dispatch -L 1 --json databaseId,headSha,status --jq '.[] \| [.databaseId,.headSha,.status] \| @tsv'` (repeat until it prints a row whose headSha is the GREEN commit), then `gh run watch -R bg002h/refugium-wallet <id> --exit-status`, then `gh run view -R bg002h/refugium-wallet <id> --json jobs --jq '.jobs[] \| [.name,.conclusion] \| @tsv'` | `left: Refused("The hand-back C:\...\a-folder could not be read (Access is denied. (os error 5)). ...")`; `Summary ... 2356 tests run: 2355 passed, ... 1 failed` | the `windows (nextest; x86_64-pc-windows-gnu)` job `success` (0 failed) and every other job of the run `success` or `skipped` as on a nightly |
| R2 Linux regression | local, Linux | `. ~/bin/jobserver-env && build-at-const-path nix develop .# -c cargo nextest run --locked -p refugium-view --test w2_sitting --build-jobs 6 -j 6` | `129 tests run: 129 passed, 1 skipped` | same (author ran it with C1+C2: `129 tests run: 129 passed, 1 skipped`, `cx1205_rwa3_handback_cap_edge` PASS) |
| R3 cross clippy | local, Linux | `. ~/bin/jobserver-env && build-at-const-path nix develop .# -c cargo clippy --locked -p refugium-view --all-targets --target x86_64-pc-windows-gnu -- -D warnings` | rc 0 | rc 0 (author ran it with C1+C2: rc 0; this is the only local compile of the `cfg(windows)` blocks) |
| R4 format | local | `. ~/bin/jobserver-env && build-at-const-path nix develop .# -c cargo fmt --all -- --check` | rc 0 | rc 0 (author ran it with C1+C2) |

Why no RED dispatch on the branch: the doc commit changes only `design/`, so the branch's code at the RED commit is `35c64c64`'s,
and run 47999585876 already shows R1 failing on it with the expected text; a second Windows run would show the same. The ci.yml
`windows` job runs on `workflow_dispatch` when `full` is true (ci.yml:120-130 inputs, :337 `if:`), and `decide` always runs a
manual run (ci.yml:158-163), so the GREEN dispatch above runs it on the branch.

Gate for the PR: the PR's own CI (every job green) plus the R1 GREEN dispatch on the PR head. No `.github/` change.

## 4. Tests that change

None. R1 is unchanged and already expects `not a regular file`. No new row (FOLLOWUPS F1 records the untested siblings).

## 5. Review class

`coordinator/scripts/review-class.sh <wt> 35c64c64` on a temporary commit of C1+C2 printed:

    B funds path (2 files):
      crates/refugium-view/src/create/sitting.rs
      crates/refugium-view/src/create/sitting/offline.rs
    ---
    REVIEW: s1 Opus design/threat slice with executed probes; s2 Sonnet tests-can-fail against mutation-gate survivors.

Class B by location (create/ is listed as a funds path). By behaviour the change only alters which refusal text a Windows holder
sees for a folder; no amount, key, descriptor or address is touched. B stands (the class is never lowered); the s1 slice should
check D2's security note (backup semantics and `SeBackupPrivilege`) and that Unix code is unchanged; s2 should note that R1 is the
only row that kills a removal of C1, and that it runs only on the Windows job; nothing kills a removal of C2 (F1).

## 6. Proposed FOLLOWUPS lines (direct-pushed after the PR merges; owner none)

F1: `- [rw-win-nonfile-sibling-rows] status=open grade=N kind=test owner=none filed=2026-12-08 src=design/FIX_rw_handback_folder_windows.md repo=rw :: No row puts a folder at the closing-out path (W2-C-03 with not a regular file) or at an offline publish path (A conflicting file exists at <path>.); FIX_rw_handback_folder_windows C1/C2 give them the Windows open flag, but only cx1205_rwa3_handback_cap_edge (3) runs a folder on the windows job.`

F2: `- [rw-cx1205-d6-order-lost] status=open grade=N kind=docs owner=none filed=2026-12-08 src=design/FIX_rw_handback_folder_windows.md refs=rw-win-nonfile-sibling-rows repo=rw :: d3863349 (rw#257) replaced FIX_cx1205_rw_create D6's metadata-before-open read with open-then-check and did not amend D6, whose every-platform reason it dropped; the Windows folder text regressed (nightly 47999585876). D6 still describes the old order.`
