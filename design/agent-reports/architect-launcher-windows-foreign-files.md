architect launcher-windows-foreign-files: 1 answered; 0 prior rulings changed

# Architect: launcher_windows foreign files (S5, rw#83)

Worktree /scratch/cache/build-w14s2-s5, head 43f9831. Inputs read: the brief and
implementer report, `crates/mr-gui/tests/launcher_windows.rs`, the CI log of run
42442917360, `memory/refugium-wallet-ci-runners.md`, and Microsoft's GetTempPath2W text.

## Facts checked (run, not taken from the report)

- Windows job 128618816311 (runner `refugium-wallet-ci-windows`) failed all 5 tests
  (log lines 1346-1426, `FAIL [~150 s]`), each listing exactly
  `C:\WINDOWS\ServiceProfiles\NetworkService\AppData\Local\Microsoft\PowerShell\StartupProfileData-NonInteractive`.
  The 5 tests ran from 04:21:17 to 04:23:54 (log lines 555 and 1346).
- The writer was identified. In run 42445993880, the windows job started at
  04:20:41Z on **`refugium-wallet-ci-windows-2`**. On the same VM, also as NETWORK
  SERVICE (memory file: "all 4 Windows runner services"), it ran its pwsh job hook and its
  pwsh step "Stop processes left in the target dirs" at 04:21:41-04:21:42. That is
  inside our window. The jobs API gives those step times. So the "foreign" profile is
  the one profile shared by every runner service on the VM. Neither mr-gui nor
  refugium-view mentions PowerShell (grep: only `.github/workflows/ci.yml:277`).
- The child runs as the same account. Its Known Folder API writes would land in
  exactly this NetworkService profile. On Windows the launcher starts only its own exe
  (`crates/mr-gui/src/launcher.rs:221-223`; osascript and the helper spawns are cfg
  macos/unix, `launcher.rs:490,508,518`).
- The child's temp path comes from the environment. GetTempPath2W (MicrosoftDocs
  sdk-api `nf-fileapi-gettemppath2w.md` lines 79-84) applies to a non-SYSTEM process
  and uses "1. ... TMP 2. ... TEMP 3. ... USERPROFILE 4. The Windows directory". It
  never uses the Known Folder. `Sandbox::command` (test lines 159-165) redirects all
  three into `watched`, so a temp file the child writes is caught by `walk` (lines
  174-177).

## Q1. Which option? Answer: (d'), a fixed list of foreign subtrees under the real `%LOCALAPPDATA%`

The guarantee to keep: **the child writes no file anywhere under the real
`%LOCALAPPDATA%`/`%APPDATA%`, except in subtrees where either (i) the child's own
writes would be redirected into `watched` and caught by `walk`, or (ii) only a
program the child never starts writes.** Two subtrees qualify:
`<LOCALAPPDATA>\Temp` (by (i), GetTempPath2W) and
`<LOCALAPPDATA>\Microsoft\PowerShell` (by (ii), PowerShell's own startup and
module caches). Both are matched by path component, case-insensitive, and only
under LOCALAPPDATA. These subtrees are skipped at scan time, alongside the
harness exclusions already in `skipped`. `is_foreign_shapes_file` is deleted,
because the `Temp` rule covers it: `write_shapes` writes only under `temp_dir()`
(`refugium-view/src/create/run.rs:74-90`). Both observed foreign files, plus the
d6c7a4b plant, are under these two subtrees.

Why. Brian's first priority is no false PASS, and each rule keeps the
guarantee by an OS fact, not by a file name. The shapes-name rule handled
one writer. The other runner services can write any temp name (MinGW download,
nextest, rustc, other repos' tests), so a `Temp` subtree rule closes that class
for good. (a) on its own is whack-a-mole: one file name per red CI.
(b) is rejected: the foreign write (04:21:41) falls inside the child's window
(04:21:17-04:23:54), so filtering on mtime removes nothing. (c) is rejected: a
`concurrency:` group in ci.yml cannot cover the mnemonic-refugium runners or OS
services on the same VM, and it gives up the second Windows runner. (d) as phrased
is rejected: on CI the NetworkService profile *is* the child's real profile.
Dropping it makes the real-folder check on CI cover nothing (a false PASS by
construction).

Residual risk, accepted: a different foreign writer outside these two subtrees
(for example a .NET/NuGet cache written by another runner's job) would fail the
test again. The **admission rule for any future entry** is the (i)/(ii) test
above, cited in the doc comment. An entry that passes neither test is a STOP to
the architect. The structural cure is a separate Windows account per runner
service, so the profiles are not shared. That is a CI VM change and is **Brian's
alone**. Recommend raising it with him if a third foreign writer appears.

### Exact change (crates/mr-gui/tests/launcher_windows.rs, test-only)

1. Module doc, lines 13-15. Replace the bullet with:
   `//! - Nothing is written under the profile, AppData or temp directories: the`
   `//!   redirected ones, and the real `%LOCALAPPDATA%`/`%APPDATA%` too, which the`
   `//!   Known Folder API returns whatever the environment says (except`
   `//!   [`FOREIGN_SUBTREES`], which other processes on the account write).`
2. In `impl KnownFolders`, replace the body of `skipped` (lines 54-57) with:
   ```rust
   fn skipped(p: &Path) -> bool {
       let tmp = std::env::temp_dir();
       p.starts_with(&tmp)
           || p.starts_with(env!("CARGO_TARGET_TMPDIR"))
           || std::env::var_os("LOCALAPPDATA")
               .is_some_and(|l| under_foreign_subtree(Path::new(&l), p))
   }
   ```
   Add one sentence to the end of the `KnownFolders` doc (line 42): `So are
   [`FOREIGN_SUBTREES`] of the real %LOCALAPPDATA%.`
3. In `changed_since`, delete the line `.filter(|(p, _)| !is_foreign_shapes_file(p))`.
4. Replace `is_foreign_shapes_file` and its doc (lines 97-121) with:
   ```rust
   /// Subtrees of the real `%LOCALAPPDATA%` that other processes on this account
   /// write while a test runs (on CI: the other runner services on the VM, all
   /// NETWORK SERVICE). An entry is admitted only if the child cannot write there
   /// unseen:
   /// - `Temp`: the child's temp path comes from GetTempPath2W, which reads TMP,
   ///   then TEMP, then USERPROFILE (all redirected into `watched`), never the
   ///   Known Folder, so a child temp file is caught by `walk`.
   /// - `Microsoft\PowerShell`: PowerShell's startup and module caches. On
   ///   Windows the launcher starts only its own exe, never PowerShell.
   const FOREIGN_SUBTREES: [&[&str]; 2] = [&["Temp"], &["Microsoft", "PowerShell"]];

   /// `p` is `local` + one of [`FOREIGN_SUBTREES`] (the directory itself or below
   /// it), by whole path components, ignoring ASCII case.
   fn under_foreign_subtree(local: &Path, p: &Path) -> bool {
       let Ok(rel) = p.strip_prefix(local) else {
           return false;
       };
       let rel: Vec<_> = rel.components().map(|c| c.as_os_str().to_string_lossy()).collect();
       FOREIGN_SUBTREES.iter().any(|t| {
           rel.len() >= t.len() && t.iter().zip(&rel).all(|(a, b)| b.eq_ignore_ascii_case(a))
       })
   }
   ```
5. Replace the unit test `foreign_shapes_filter_is_exact` (lines 690-699) with:
   ```rust
   #[test]
   fn foreign_subtrees_are_exact() {
       let l = Path::new("C:/u/AppData/Local");
       let y = |p: &str| under_foreign_subtree(l, Path::new(p));
       assert!(y("C:/u/AppData/Local/Temp"));
       assert!(y("C:/u/AppData/Local/Temp/refugium-shapes-1-2.txt"));
       assert!(y("C:/u/AppData/Local/TEMP/sub/x.bin"));
       assert!(y("C:/u/AppData/Local/Microsoft/PowerShell/StartupProfileData-NonInteractive"));
       assert!(!y("C:/u/AppData/Local/Tempest/x"));
       assert!(!y("C:/u/AppData/Local/Microsoft/PowerShellX/y"));
       assert!(!y("C:/u/AppData/Local/Microsoft/x"));
       assert!(!y("C:/u/AppData/Local/x/Temp/y"));
       assert!(!y("C:/u/AppData/Roaming/Temp/x"));
       assert!(!y("C:/u/AppData/Local/refugium-shapes-1-2.txt"));
   }
   ```
   I compiled the helper and this test standalone with rustc --test on Linux:
   `test result: ok. 1 passed` (forward-slash paths, so it also holds on Windows).
   It was not compiled inside the crate. Windows clippy runs only in CI.

### RED/GREEN for the implementer (workflow dispatch, per lessons lines 28/36)

- RED, on unmodified 43f9831 plus a scratch commit. The plant writes a new file
  `%LOCALAPPDATA%\Microsoft\PowerShell\refugium-plant-<pid>.txt` before each child
  run, then removes it at the end. Do not touch the real StartupProfileData file:
  it is a live cache on a shared VM. Expect all 5 tests to fail, listing that path.
  Keep the d6c7a4b Temp plant in the same commit.
- GREEN: the fix on top of both plants. The 5 launcher_windows tests and
  `foreign_subtrees_are_exact` pass. Then drop the plants, and require one more
  Windows run with no plant to be green.
- Local gates: fmt, clippy `-p mr-gui --all-targets -D warnings`, and the full Linux
  nextest, as in the previous brief.
- Closures: the GREEN commit closes the FOLLOWUP `launcher-windows-real-temp-race`
  (design/FOLLOWUPS.md:2967). The coordinator also closes deferred-minor #5
  (coordinator `status/deferred-minors.md:30-35`), which is the same PowerShell flake.

Fold needed: yes. Test-only, Sonnet implementer, brief = the steps above. There
is no product or printed-text change and no manual change.

## Open (not mine)
- Brian's alone: a separate Windows account per runner service on the CI VM
  (removes the shared profile). Only if a third foreign writer appears.

Essential files:
- /scratch/cache/build-w14s2-s5/crates/mr-gui/tests/launcher_windows.rs:1-16, 37-121, 141-196, 690-699
- /scratch/cache/build-w14s2-s5/crates/mr-gui/src/launcher.rs:221-223
- /scratch/cache/build-w14s2-s5/crates/refugium-view/src/create/run.rs:72-90
- /scratch/cache/build-w14s2-s5/design/FOLLOWUPS.md:2967-2973

Counts: 0 Critical, 0 Important, 0 Minor (1 question answered; 0 prior rulings changed)
