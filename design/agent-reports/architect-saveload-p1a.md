architect saveload-p1a: 5 answered; 0 prior rulings changed

# Architect: save/load P1a open points (rw#86, head a14062c)

Inputs read: build-saveload-p1a.md:18-23; SPEC SL-2 (:68-147), SL-4 steps (:205-219), SL-5 (:255-269),
SL-7 (:300-318); PLAN Names (:45-65), STOP list (:91-107), D-8 (:155-158), P1a (:211-222), protocol
(:185-207), P1a Rows (:449-477); file.rs:279-305, 312-391, 395-460, 482-538; format.rs:142-196, 326-380;
save_file.rs:77-187, 262-274, 560-600, 727-833, 866-934; scan_record.rs:526-545; review-plan-saveload-r1.md:128-138.
Secret handling not ruled (saveload-p1a-secret-review). No new T-text anywhere (SL-19): every case below
uses a text the spec already has.

## Q1. `save` with an item id not in the body -> `Changed`, file closed. CONFIRMED.
Why: the id is checked against `self.body`, the window's own copy (file.rs:497-499), never the bytes on
disk, so a miss is only a caller holding a stale id. In phase 1 no flow reaches it: a file with no
Create draft gives T14 and releases the lock (SPEC :276-277, D-8 PLAN :155-158), and phase 3's Delete runs
from the list with no item open (SPEC :348-351). The fail-closed requirement: nothing written (holds: the
`else` returns before `seal`/`write_tmp`, file.rs:497-528), and the window stops writing to a file it no
longer agrees with. Closing keeps SL-7's invariant that T20 means "no open file" (SPEC :311-315) and
SL-4's "next Save is a first save", so the draft goes to a new file: no data loss. A new variant would
need a new text (SL-19 forbids inventing one); T20's wording is imprecise for a case that is a bug.
Change (code comments only, no spec edit): `SaveError::Changed` doc (file.rs:220-221) gains ", or the
item to save is not in the body this window holds (a caller's stale id)"; `save`'s doc (file.rs:477-481)
gains "An `item` not in the body is `Changed`: nothing is written and the file is closed."
New row `slp1_save_unknown_item_changed` (P1a, view, save_file). Expected: on a created file,
`save([0xEE; 16], &[draft(2, 10)])` returns `Err(SaveError::Changed)`; afterwards `!f.is_open()`,
`!f.k1_is_held()`, `lock_is_free(&path)`, the file's bytes equal those read before the call, no
`tmp_path(&path)` exists, and the `TestOps` log gained no `create` entry; a following `save` with the
real id also returns `Err(SaveError::Changed)`. Catches: a save that appends a new item, writes, or
returns `Changed` while keeping the lock and K1. RED by plant: `else { return Err(SaveError::Changed); }`
(no `self.changed()`) at file.rs:497-499 fails the `is_open` assertion.

## Q2. `create`: existence-check error other than NotFound -> `CreateError::Write`. CONFIRMED for the
first check; the LAST check is fail-open and is REPLACED.
Why: T17 "could not write <path>: <error>" (SPEC :304-306) is true (Refugium cannot create the file
there) and carries the OS error; SL-4 step 4 sends write and lock failures to SL-7's text (SPEC
:217-219); `CreateError` has no read variant and adding one adds no holder value. But the second check,
file.rs:377 `if svc.ops.len(path).is_ok()`, treats any error (EACCES, EIO, ESTALE) as "no file" and goes
on to `rename`, which replaces a file that may exist. That breaks SL-2 "Creation never replaces an
existing file" (SPEC :130-132) on the error path. (A grade is not asked of me; the coordinator grades it.)
Change, file.rs `OpenFile::create`. Replace lines 377-380 with:
```rust
        // The last check, under the lock, just before the rename: only a
        // NotFound goes on; an error is a refusal, never "no file".
        match svc.ops.len(path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Ok(_) => {
                let _ = svc.ops.remove(&tmp);
                return Err(CreateError::Exists);
            }
            Err(e) => {
                let _ = svc.ops.remove(&tmp);
                return Err(CreateError::Write(e));
            }
        }
```
Lines 323-327 stay. `CreateError::Write` doc (file.rs:213) becomes "The write failed, or a check for an
existing file failed other than NotFound (T17); the `.tmp` is removed."
Test seam (save_file.rs `enum Fail`, :77-83): add `Stat` and `StatAfterTmp`. `TestOps::len` returns
`Err(io::Error::new(io::ErrorKind::PermissionDenied, "injected stat failure"))` when failing `Stat`, or
when failing `StatAfterTmp` and `self.log()` holds an entry starting `"create "`; otherwise `StdOps.len`.
New row `slp1_create_stat_error_fails_closed` (P1a). Expected: (a) with `Fail::Stat`, `create` returns
`Err(CreateError::Write(e))` with `e.kind() == PermissionDenied`, the log holds no `create` entry, and no
file, no `.tmp`, lock free; (b) with `Fail::StatAfterTmp`, the same `Err(CreateError::Write(e))`,
PermissionDenied, no file at the path, no `.tmp`, lock free. Catches: a failed existence check read as
"no file" (a rename over a file that may exist). RED: leg (b) fails on head a14062c (create returns Ok).

## Q3. KDF failure -> `CreateError::Write` (create), `OpenError::Read` (open). CONFIRMED.
Why: `derive` errs only when argon2 rejects the parameters (format.rs:154-165; `alloc` feature,
Cargo.toml:42, so an allocation failure aborts rather than returning Err); with `V0`/`TEST` constants it
is unreachable, and only a build defect reaches it. Neither mapping writes anything (create derives
before `write_tmp`, file.rs:346-347 vs 375) and both release the lock (a local dropped on return). T13
would be a wrong result: it tells the holder the password is wrong and invites endless retries (SPEC
:264-267). A panic would strand the dialog on T7/T12 on the worker thread. T17/T18 with the argon2
message is the honest text. Tie with a new variant broken by smaller spec: no new variant.
Change: none in code. New row `slp1_kdf_error_fails_closed` (P1a). Expected: with `services(..)` whose
`kdf` is `KdfParams { m_kib: 1, passes: 1, lanes: 1 }`, `create` returns `Err(CreateError::Write(_))`,
the log holds no `create` entry, no file, lock free; `open` of a file made with `KdfParams::TEST`,
through such services, returns `Err(OpenError::Read(_))` (not `Unreadable`), lock free. Catches: a KDF
failure shown as T13, or a write after a failed derivation. RED by plant: `.map_err(|_| OpenError::Unreadable)`
at file.rs:421.

## Q4. `sync_dir` errors ignored. CONFIRMED.
Why: SL-2 orders the folder flush "in the order the scan record does" (SPEC :122-126), and the scan
record ignores it (scan_record.rs:538-545 "Best effort: some file systems refuse it"). The rename has
already succeeded, so the file holds the new body; returning Err would skip `self.body`/`body_nonce`
updates (file.rs:528-530), and the next save would see the new nonce on disk and show T20 and close a
file that did not change: a wrong result. Some file systems (FUSE, network) refuse a folder fsync every
time, so propagating would also make every save there T17 forever. Durability loss is bounded: a crash
before the folder reaches disk leaves the previous whole file.
Change: none in code. Seam: add `Fail::SyncDir` (`sync_dir` returns `Err(injected("sync_dir"))`, after
its log entry). New row `slp1_folder_flush_error_ignored` (P1a). Expected: with `Fail::SyncDir`, `create`
returns Ok and `save(id, ..)` returns Ok twice in a row (the second not `Changed`), the log holds
`sync_dir` after each `rename`; with the fault cleared, a reopen under the password shows the second
save's records. Catches: a folder flush failure reported as a failed save, or one that leaves the
window's nonce stale (a false T20 next). RED by plant: `svc.ops.sync_dir(folder(path))?;` at file.rs:299.

## Q5. The three minor readings.
(a) Wrong-size file -> T13 with no KDF: CONFIRMED (plan r1 M-5, review-plan-saveload-r1.md:128). SL-2's
equal work is "for any password" (SPEC :102-104); a file's size is public, so skipping the KDF on a wrong
size reveals nothing the size does not, and SL-2 names "a file of the wrong size" as the one failure
(SPEC :105-106). Fold, PLAN :464 `sl1_wrong_password` Catches cell: "a different text or timing for a
truncated or random file, or a lock left held after T13" -> "a different text for a truncated or random
file, a different timing for a wrong and a right password on a whole file, or a lock left held after T13".
(b) 25-byte layout check in `slp1_body_parse_outcomes`: placement CONFIRMED (M-15 names a row
`slp1_format_layout` that does not exist), the check REPLACED: it is incomplete. save_file.rs:766-772
assert only the test helper's own bytes; :797-803 check `encode(parse(x)) == x`, which a symmetric
parse+encode error (e.g. kind and saved-at swapped in both) passes; no test asserts a parsed item's
`kind` (grep `\.kind` in save_file.rs hits only :396, a record kind). Add to the row, after :797:
```rust
    // The layout, field by field, in both directions (a symmetric error fails here).
    let probe = item_record_bytes(0xA5, 2, 0x1122_3344_5566_7788);
    let one = Body::parse(&body_with_l(probe.len() as u32, &probe)).unwrap();
    assert_eq!(one.items.len(), 1);
    assert_eq!(one.items[0].id, [0xA5u8; 16]);
    assert_eq!(one.items[0].kind, 2);
    assert_eq!(one.items[0].saved_at, 0x1122_3344_5566_7788);
    let built = Body { items: vec![Item { id: [0xA5; 16], kind: 2, saved_at: 0x1122_3344_5566_7788, records: vec![] }] };
    assert_eq!(built.encode().unwrap(), body_with_l(probe.len() as u32, &probe));
```
(import `Item` if not imported). Fold, PLAN :471 Catches cell appends "; an item record laid out other
than id 0..16, kind 16, saved-at 17..25 LE, in parse or encode". RED by plant: in format.rs parse and
encode both, write/read saved-at at 16..24 and kind at 24.
(c) 8 GiB sparse on Unix only, 5 MiB on Windows, no-read asserted on all: CONFIRMED (M-6's own fix,
review-plan-saveload-r1.md:129; save_file.rs:732-750). The read count (`reads == 0`) is the real guard;
the 1 s bound stays (no KDF and no read run, and TEST params). Fold, PLAN :470 Expected: "(a sparse 8
GiB file ...)" -> "(on Unix a sparse 8 GiB file, on Windows a 5 MiB file; no read through `FileOps`)".

## How it lands (no further choice)
1. Plan fold (one commit): Row index (:310-334) and `FILTER P1a` (:428) gain the four rows
   `slp1_save_unknown_item_changed`, `slp1_create_stat_error_fails_closed`, `slp1_kdf_error_fails_closed`,
   `slp1_folder_flush_error_ignored` (P1a, view, save_file); the P1a Rows table gains their Expected and
   Catches cells above; the three cell edits of Q5; Implementer protocol step 2 gains: "A row added
   after its group's GREEN to pin a kept behaviour shows RED by a named plant (uncommitted); the RED
   commit message carries its failing output." No spec fold (no T-text, no SL change).
2. `RED P1a: architect rows`: the four tests, the seam variants, the Q5(b) assertions. Run each by name
   (`cargo nextest run --locked -p refugium-view --test save_file -E 'test(=<row>)'`): Q2's row fails on
   head; the other three and Q5(b) fail under their plant above. Do not re-run `red P1a`.
3. `GREEN P1a: architect rows`: the Q2 code change and the three doc comments; `green-group P1a`,
   full CI on the head (Windows job included) and the mutation gate, as already owed.
FOLLOWUPS: saveload-plan-r1-m5, -m6, -m15 close with the GREEN commit.

Brian's alone: nothing here.

Counts: 5 answered (Q1 confirm, Q2 confirm + replace last check, Q3 confirm, Q4 confirm, Q5 a/c confirm,
b replace); 4 rows added; 1 code change; 0 spec folds; 1 plan fold; 0 prior rulings changed.

## Essential files
- crates/refugium-view/src/saveload/file.rs:204-229, 292-301, 312-391, 395-421, 477-538
- crates/refugium-view/tests/save_file.rs:77-187, 262-274, 727-833, 866-909
- crates/refugium-view/src/saveload/format.rs:326-395
- design/PLAN_gui_save_load_v0.md:185-207, 304-334, 426-428, 449-477
- design/SPEC_gui_save_load_v0.md:102-106, 122-132, 205-219, 264-277, 300-318
