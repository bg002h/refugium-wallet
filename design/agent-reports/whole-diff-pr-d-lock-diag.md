wd-pr-d-lock-diag: 0C/0I/3M/2N

# PR #42 (PR D, lock diagnostics) whole-diff review r1

Reviewer: Opus, medium. Code head c84b1d2 (report head 7d052b3), base f2822557.
Scope: whole diff f2822557..c84b1d2 against Brian's M1/M4 words and the coordinator design.

## Verdict on the one question

No Critical or Important. No false network-folder claim (statfs failure / unknown
macOS name / GetDriveType 0,1 -> Unknown -> no note; unknown Linux magic -> Local ->
no note unless the error itself says "no lock"; FUSE/9p never claimed; magics checked:
NFS 0x6969, SMB 0x517B, CIFS 0xFF534D42, SMB2 0xFE534D42, AFS 0x5346414F/0x6B414653,
Coda 0x73757245, NCP 0x564C, Ceph 0x00C36400). Liveness is "not running" only on
Gone or a start-time mismatch on the same host name; /proc read errors other than
NotFound, macOS non-ESRCH, Windows non-ERROR_INVALID_PARAMETER and a missing start
time all give CannotTell. No hang: the app always wires the pacer (child.rs), and
Cancel appears with the holder after 3 s. Cancel acts only before the lock is taken,
so nothing is half-written. Exclusivity on Windows holds: new-vs-new lock the same
byte at 2^62 (OffsetHigh 0x4000_0000, Offset 0, length 1); new-vs-pre-PR builds also
exclude, since std's Windows `File::lock` locks [0, 2^64-1), which covers 2^62. The
lock file is opened with truncate(false), so a waiter never clobbers the holder text.

## Mutations (scratch copy, lock_diag + rescan_offer binaries, 29 tests)

| mutation | killed by |
| --- | --- |
| liveness ignores start time | lock_diag_liveness_same_host |
| note added whenever fs Local/Unknown | lock_diag_note_only_when_true, lock_diag_run_lock_error_note |
| Linux /proc NotFound -> CannotTell | lock_diag_liveness_same_host |
| write_holder writes nothing | lock_diag_holder_round_trip |
| take_lock ignores Cancel | lock_diag_run_cancel_refuses_scan, lock_diag_run_end_write_cancel_silent (+2 timeouts) |
| unknown Linux magic -> Network | lock_diag_classifier_fs_types |
| clear_holder no-op | lock_diag_holder_round_trip |
| parse accepts trailing lines | lock_diag_holder_malformed |

8/8 killed. Baseline 29/29 passed.

## Minors

- M1 (lock_diag.rs `liveness`, texts.rs `Liveness::NotRunning` line): on one host a
  stable "no longer running" is never true while the lock is still held, because
  the OS lets go of flock and LockFileEx when the process exits. So when it stays on
  screen, the claim is false. A reader may then delete `scan-records.lock`, and on
  Unix that lets two writers in. It is Minor under the likelihood test: the wait
  fails closed, no text advises deleting the lock, and the path needs two or more
  unusual conditions:
  - another instance holds the lock for more than 3 s; and
  - one of these: (a) two machines with the same host name share the config folder
    over a network; (b) the instances run in different pid namespaces (containers),
    or /proc is mounted hidepid with different users; or (c) stale holder text from
    a crashed holder, while the current holder writes none (a pre-PR build, or a
    failed best-effort write_holder).

  Fix: when the probe says Gone or a different start time while the lock is still
  held, say the process the lock file names is gone and another process holds the
  lock. Do not say the holder is not running.
- M2 (watch.rs `cancel_lock_wait`, scan_record.rs `take_lock`): Cancel can race
  with the run taking the lock. If the holder line is still shown when the lock is
  taken, the flag is still set, the scan starts anyway, and the flag stays true for
  the rest of the run. Later, at row E13, `record_waiting` gives up after its first
  WouldBlock, silently, and the user never sees a wait. This fails safe (the pending
  line stays, so the offer stays). Fix: clear the flag when a take_lock ends, or
  honour it only while a wait is shown.
- M3 (lock_diag.rs `write_holder`/`read_holder`): reading can race with
  `set_len(0)` plus `write_all`. A waiter can briefly read an empty file ("unknown
  holder") or a host name cut short. A cut-short name shows "on another computer,
  <prefix>". The next 100 ms re-read corrects it, and exclusivity is not affected.

## Nits

- N1: On macOS, a host name that changes between the holder's write and the read
  (DHCP, `.local`) shows the same computer as "another computer". No liveness claim
  is made, so nothing harmful follows.
- N2 (macOS `process_start`): when `proc_pidinfo` returns a size that is neither 0
  nor `want`, errno is not fresh, so a stale ESRCH could read as Gone. Treat any
  `got != want` with `got > 0` as CannotTell.

## Checked, no finding

- Advice lens. Note texts are true when shown ("often"/"common" hedge; NoLocks only on
  ENOLCK/EOPNOTSUPP/ENOTSUP/Unsupported or Win 1/50). Cancel text "Try again when
  the other Refugium has let go of the lock": E38 returns to Watching with the offer,
  E39 keeps the pre-existing retry path. "Cancel stops waiting and leaves the scan
  record as it is" holds, since Cancel only acts before the lock is taken.
- Builder calls: Cancel -> E38/E39 own text: sound. Silent E13 Cancel: sound (keeps
  pending line, offer). One byte at 2^62: sound (see above). Note appended after
  advice: sound. LockPause in mr-gui: sound (view crate keeps no timer).
- Spec erratum D24-E7 text matches the code: fs lists, error codes, 3 s / 100 ms,
  texts, Cancel semantics, and the unknown-holder cases.
- /proc stat field 22 = fields[19] after the last ')' (correct); zombie -> Gone is correct.
