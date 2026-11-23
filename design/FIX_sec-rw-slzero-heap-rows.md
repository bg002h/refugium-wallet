# FIX_sec-rw-slzero-heap-rows: rows that read memory after a drop (secret rows rw163-s2-i1, rw163-s2-i3)

- Author: Claude Opus 5.5 (claude-opus-5-5), 2026-11-22.
- Track: small fix, class other (not a funds path). Tests only: no production code, no spec text, no printed text, no exit code, no flag, type or command changes; no toolkit-manual lockstep (no `mr`/`md-cli` change).
- Base: refugium-wallet `main` at `4656cd30`. Line numbers below are from that commit.
- Sources: coordinator `status/secret-criticals.md` rows `rw163-s2-i1-record-drop-untested` and `rw163-s2-i3-plain-clone-untested`; `agent-reports/review-rw163-zeroize-s2.md` I-1 and I-3 (plants 1 and 2); recon `agent-reports/secret-recon-rw-1122.md` (unit sec-rw-slzero-heap-rows).
- Gate: `scripts/sec-rw-slzero-heap-rows-fix-gate.sh` (committed with this document). It extracts this document's two `diff fix-*` blocks and runs every row in sections 5 and 6.

## 1. The items

| # | key | secret row | what changes |
|---|---|---|---|
| 1 | i1 | `rw163-s2-i1-record-drop-untested` | New row `slzero_record_drop_wipes_heap`: it reads the freed record's own bytes after `drop` and fails when `Drop for Record` (format.rs:326-328) no longer zeroizes `data` |
| 2 | i3 | `rw163-s2-i3-plain-clone-untested` | New row `slzero_preview_and_save_leave_no_heap_copy`: it counts copies of a marker record's bytes in the process's writable memory around `preview_save` (file.rs:613-622) and `save` (`commit`, file.rs:661-704), and fails when either leaves a plain copy behind. A third row, `slzero_save_encode_leaves_no_heap_copy`, does the same around `save` with a kind that `save` keeps, so the body `commit` encodes and seals holds the marker (the first row's marker kind is replaced before `commit` encodes). The comment of `slzero_commit_clone_is_zeroizing_type` (save_file.rs:8876-8877) says it checks types only |

Blocks are tagged ```` ```diff fix-<kind>-<key> ````: T a test that changes, R new rows. The build applies them in document order with `git apply --recount` (the gate does this).

| block | kind | file |
|---|---|---|
| `fix-T-comment` | T | crates/refugium-view/tests/save_file.rs (the comment of `slzero_commit_clone_is_zeroizing_type`) |
| `fix-R-rows` | R | crates/refugium-view/tests/save_file.rs (after `slzero_argon2_zeroize_feature_on`, the end of the file: three helpers, two constants, three rows) |

Commit: one commit, blocks `fix-T-comment` and `fix-R-rows`. There is no production change, so there is no GREEN code commit: the rows pass on the base, and their RED is the plants of section 5 (each plant is the defect the secret row names; each is seen to pass every existing row and to fail a new one).

## 2. What the holder sees

Nothing changes. The rows only read this test process's own memory (`/proc/self/maps`, `/proc/self/mem`).

## 3. How the rows read memory (and why there is no noise margin)

- Marker: 64 bytes, byte i = `(i * 7 + 0x5b) mod 256`. No byte is 0 (that would need i = 243), so a zeroized byte never matches.
- Checked bytes: 16..64 only. glibc's `free()` writes its own list pointers over a freed block's first 16 bytes; the other 48 bytes are what a missing zeroize leaves. (Rust's `Vec::zeroize` zeroes the whole capacity, then the block is freed.)
- `slzero_record_drop_wipes_heap` does not scan. It opens `/proc/self/mem` first, takes `r.data.as_ptr()`, reads the 64 bytes there into a stack array (positive control: all 64 match), drops `r`, and reads the same address again. Nothing allocates between the drop and the read, so no other allocation can reuse the block. Reading through `/proc/self/mem` is a file read, not a Rust dereference of freed memory (no UB). It asserts that none of bytes 16..64 still matches.
- `slzero_preview_and_save_leave_no_heap_copy` must find a copy whose address it does not know, so it counts copies of bytes 16..64 in every `rw` mapping except `[v*]` ones (`[vvar]`, `[vsyscall]`), through `/proc/self/mem` in 1 MiB chunks that overlap by 47 bytes. The scan itself allocates nothing (the caller makes the maps buffer, 1 MiB capacity, asserted not to grow, and the chunk buffer), keeps no copy of the marker (it compares with `slzero_marker_byte`), and does not count a match inside its own chunk buffer. So the only copies it can see are the program's.
- The trial row of review I-1 counted copies of a needle held on the heap with a fresh buffer per mapping; its counts were 24 and 26, which is the noise the recon asked about. The design above removes those sources: the measured counts are exact and the same on every run (section 6: before 1, after the preview 1, after the save 0 on the base; P2 gives after 2, P3 gives after 1).
- Scope: these counts hold under nextest's one test per process (the CI command, `cargo nextest run --locked --workspace --all-targets`). Under plain `cargo test`, other test threads share the heap; their allocations can overwrite stale copies (a count can fall) and the live marker of `slzero_record_drop_wipes_heap` on another thread might add one (a count might rise; not seen in 40 plain `cargo test` runs), so a plant could be missed there and a clean tree is not guaranteed to pass.
- Limit: a plain copy that is freed and whose chunk a later same-size allocation reuses before the scan is not seen (with a kept-kind marker, `edit_rewrite`'s `old.clone()` reuses the chunk and P2/P3 pass). The rows catch the plants as placed; they are not a proof that no freed plain copy exists.
- Platform: all three rows and their helpers are `#[cfg(target_os = "linux")]`; on Windows (CI's windows job) they compile out.

## 4. Tests that change

`slzero_commit_clone_is_zeroizing_type` (save_file.rs:8875): its comment no longer claims the row proves no plaintext clone is left; it names the row that checks memory. The assertions do not change.

```diff fix-T-comment
diff --git a/crates/refugium-view/tests/save_file.rs b/crates/refugium-view/tests/save_file.rs
--- a/crates/refugium-view/tests/save_file.rs
+++ b/crates/refugium-view/tests/save_file.rs
@@ -8874,7 +8874,8 @@ fn slzero_record_and_body_are_zeroize_on_drop() {
 #[test]
 fn slzero_commit_clone_is_zeroizing_type() {
     // `commit` and the previews work on `self.body.clone()`; the copy is a `Body`, and the
-    // preview hands back an `Item`: both zeroize on drop, so no plaintext clone is left behind.
+    // preview hands back an `Item`: this row checks only that those types are `ZeroizeOnDrop`.
+    // `slzero_preview_and_save_leave_no_heap_copy` checks that no plaintext copy is left behind.
     fn clone_of<T: Clone>(t: &T) -> T {
         t.clone()
     }
```

## 5. New rows

```diff fix-R-rows
diff --git a/crates/refugium-view/tests/save_file.rs b/crates/refugium-view/tests/save_file.rs
--- a/crates/refugium-view/tests/save_file.rs
+++ b/crates/refugium-view/tests/save_file.rs
@@ -8946,3 +8947,163 @@ fn slzero_argon2_zeroize_feature_on() {
         "argon2's zeroize feature is off:\n{text}"
     );
 }
+
+// ---- slzero heap rows: read the process's memory after a drop ----------------------------
+
+/// Byte `i` of the heap-scan marker. No byte is zero, so a zeroized byte never matches.
+#[cfg(target_os = "linux")]
+fn slzero_marker_byte(i: usize) -> u8 {
+    (i as u8).wrapping_mul(7).wrapping_add(0x5b)
+}
+
+/// The marker's length.
+#[cfg(target_os = "linux")]
+const SLZERO_MARKER_LEN: usize = 64;
+
+/// The rows match the marker from this byte on: free() may write its own data over a freed
+/// block's first 16 bytes, and the rest is what a missing zeroize leaves.
+#[cfg(target_os = "linux")]
+const SLZERO_TAIL: usize = 16;
+
+#[cfg(target_os = "linux")]
+fn slzero_marker() -> Vec<u8> {
+    (0..SLZERO_MARKER_LEN).map(slzero_marker_byte).collect()
+}
+
+/// Copies of the marker's bytes 16..64 in this process's writable mappings, read through
+/// /proc/self/mem. It allocates nothing (the caller makes `maps` and `buf`), holds no copy of
+/// the marker (it compares against `slzero_marker_byte`), and skips matches inside `buf`.
+#[cfg(target_os = "linux")]
+fn slzero_heap_copies(maps: &mut Vec<u8>, buf: &mut [u8]) -> usize {
+    use std::io::Read;
+    use std::os::unix::fs::FileExt;
+    let want = SLZERO_MARKER_LEN - SLZERO_TAIL;
+    let first = slzero_marker_byte(SLZERO_TAIL);
+    let own = buf.as_ptr() as u64..buf.as_ptr() as u64 + buf.len() as u64;
+    maps.clear();
+    let cap = maps.capacity();
+    fs::File::open("/proc/self/maps")
+        .unwrap()
+        .read_to_end(maps)
+        .unwrap();
+    assert!(maps.len() < cap, "the maps buffer grew");
+    let mem = fs::File::open("/proc/self/mem").unwrap();
+    let step = buf.len() - want + 1;
+    let mut n = 0;
+    for line in maps.split(|&b| b == b'\n') {
+        let mut field = line.split(|&b| b == b' ').filter(|f| !f.is_empty());
+        let (Some(range), Some(perm)) = (field.next(), field.next()) else {
+            continue;
+        };
+        let name = field.nth(3).unwrap_or(b"");
+        if !perm.starts_with(b"rw") || name.starts_with(b"[v") {
+            continue;
+        }
+        let range = std::str::from_utf8(range).unwrap();
+        let (a, b) = range.split_once('-').unwrap();
+        let (a, b) = (
+            u64::from_str_radix(a, 16).unwrap(),
+            u64::from_str_radix(b, 16).unwrap(),
+        );
+        let mut at = a;
+        while at < b {
+            let len = (b - at).min(buf.len() as u64) as usize;
+            if mem.read_exact_at(&mut buf[..len], at).is_err() {
+                break;
+            }
+            let limit = if at + len as u64 >= b { len } else { step };
+            for i in 0..limit.min((len + 1).saturating_sub(want)) {
+                if buf[i] == first
+                    && (1..want).all(|k| buf[i + k] == slzero_marker_byte(SLZERO_TAIL + k))
+                    && !own.contains(&(at + i as u64))
+                {
+                    n += 1;
+                }
+            }
+            at += step as u64;
+        }
+    }
+    n
+}
+
+#[cfg(target_os = "linux")]
+#[test]
+fn slzero_record_drop_wipes_heap() {
+    use std::os::unix::fs::FileExt;
+    let mem = fs::File::open("/proc/self/mem").unwrap();
+    let r = Record {
+        kind: KIND_NAME,
+        tier: 0,
+        data: slzero_marker(),
+    };
+    let at = r.data.as_ptr() as u64;
+    let mut seen = [0u8; SLZERO_MARKER_LEN];
+    mem.read_exact_at(&mut seen, at).unwrap();
+    assert!(
+        (0..SLZERO_MARKER_LEN).all(|i| seen[i] == slzero_marker_byte(i)),
+        "the read finds the record's bytes"
+    );
+    // Nothing allocates between the drop and the read.
+    drop(r);
+    mem.read_exact_at(&mut seen, at).unwrap();
+    let kept = (SLZERO_TAIL..SLZERO_MARKER_LEN)
+        .filter(|&i| seen[i] == slzero_marker_byte(i))
+        .count();
+    assert_eq!(kept, 0, "drop left {kept} of the record's 48 checked bytes");
+}
+
+#[cfg(target_os = "linux")]
+#[test]
+fn slzero_preview_and_save_leave_no_heap_copy() {
+    let mut maps = Vec::with_capacity(1 << 20);
+    let mut buf = vec![0u8; 1 << 20];
+    let dir = scratch("slzero_heap");
+    let path = dir.join("w.dat");
+    let secret = Record {
+        kind: KIND_CREATE_DRAFT,
+        tier: 2,
+        data: slzero_marker(),
+    };
+    let mut f = create_file(&std_services(), &path, "pw", vec![secret]);
+    let id = item_id(&f);
+    let before = slzero_heap_copies(&mut maps, &mut buf);
+    assert!(before >= 1, "the open file's body holds the marker");
+    let preview = f.preview_save(id, None, &[draft(2, 4)]).unwrap();
+    drop(preview);
+    let after_preview = slzero_heap_copies(&mut maps, &mut buf);
+    assert!(
+        after_preview <= before,
+        "preview_save left a plaintext copy: before {before}, after {after_preview}"
+    );
+    f.save(id, &[draft(2, 4)]).unwrap();
+    let after_save = slzero_heap_copies(&mut maps, &mut buf);
+    assert_eq!(
+        after_save, 0,
+        "save (commit) left a plaintext copy: before {before}, after {after_save}"
+    );
+}
+
+#[cfg(target_os = "linux")]
+#[test]
+fn slzero_save_encode_leaves_no_heap_copy() {
+    let mut maps = Vec::with_capacity(1 << 20);
+    let mut buf = vec![0u8; 1 << 20];
+    let dir = scratch("slzero_heap_kept");
+    let path = dir.join("w.dat");
+    // A kind save keeps byte for byte, so the body commit encodes and seals holds the marker.
+    let kept = Record {
+        kind: 0x7fff,
+        tier: 3,
+        data: slzero_marker(),
+    };
+    let mut f = create_file(&std_services(), &path, "pw", vec![kept]);
+    let id = item_id(&f);
+    let before = slzero_heap_copies(&mut maps, &mut buf);
+    assert!(before >= 1, "the open file's body holds the marker");
+    f.save(id, &[draft(2, 4)]).unwrap();
+    let after = slzero_heap_copies(&mut maps, &mut buf);
+    assert!(
+        after <= before,
+        "save (commit) left a copy of the encoded body: before {before}, after {after}"
+    );
+}
```

## 6. RED rows (run on the base, `4656cd30`)

Plants (the gate applies each with sed, anchored on the base's line and text, and checks the file changed):

| plant | file:line | change | the defect it stands for |
|---|---|---|---|
| P1 | format.rs:327 | delete `self.data.zeroize();` (the body of `Drop for Record`) | secret row i1 (review plant 1) |
| P2 | file.rs:619 (preview_save, after `let mut body = self.body.clone();`) | add `let plain: Vec<u8> = body.items.iter().flat_map(\|i\| i.records.iter()).flat_map(\|r\| r.data.iter().copied()).collect(); std::hint::black_box(&plain); drop(plain);` | secret row i3, preview (review plant 2, with a plain drop instead of `mem::forget`: the harder case, as the block is freed) |
| P3 | file.rs:679 (commit, same line) | the same line | secret row i3, commit |
| P4 | file.rs:683 (commit) | remove the `SecretBytes` wrapper: `let plain = body.encode().map_err(\|_\| SaveError::Full)?;` | secret row i3, commit: the encoded body (the main plaintext copy commit makes) is a plain `Vec<u8>` |

Command (inside `nix develop .#`): `cargo nextest run --locked --build-jobs 2 -j 2 -p refugium-view --test save_file --no-fail-fast slzero_`

| row | tree | expected (seen) |
|---|---|---|
| RED-1 | base + P1, no block | `6 tests run: 6 passed` (the defect: no row catches a Drop that does not zeroize) |
| RED-2 | base + P2, no block | `6 tests run: 6 passed` (no row catches a plain copy in preview_save) |
| RED-3 | base + P3, no block | `6 tests run: 6 passed` (no row catches a plain copy in commit) |
| RED-4 | base + P4, no block | `6 tests run: 6 passed` (no row catches a plain encoded body in commit) |
| GREEN | base + both blocks | `9 tests run: 9 passed`, 20 of 20 runs |
| PROOF-1 | blocks + P1 | `9 tests run: 6 passed, 3 failed`; `slzero_record_drop_wipes_heap` panics `drop left 48 of the record's 48 checked bytes`; `slzero_preview_and_save_leave_no_heap_copy` panics `preview_save left a plaintext copy: before 1, after 2`; `slzero_save_encode_leaves_no_heap_copy` panics `save (commit) left a copy of the encoded body: before 1, after 3`; 20 of 20 runs |
| PROOF-2 | blocks + P2 | `9 tests run: 8 passed, 1 failed`; `preview_save left a plaintext copy: before 1, after 2`; 20 of 20 runs |
| PROOF-3 | blocks + P3 | `9 tests run: 8 passed, 1 failed`; `save (commit) left a plaintext copy: before 1, after 1`; 20 of 20 runs |
| PROOF-4 | blocks + P4 | `9 tests run: 8 passed, 1 failed`; `save (commit) left a copy of the encoded body: before 1, after 2`; 20 of 20 runs |

The 20-run repeats are the noise check the recon asked for: every run of every state gave the same counts.

## 7. Coverage map (secret row -> row)

| secret row | sentence | row | plant that fails it |
|---|---|---|---|
| rw163-s2-i1 | Record's Drop zeroize can be removed with every row green | `slzero_record_drop_wipes_heap` (and `slzero_preview_and_save_leave_no_heap_copy`) | P1 |
| rw163-s2-i3 | a plain copy of the body in preview is not caught | `slzero_preview_and_save_leave_no_heap_copy` (preview half) | P2 |
| rw163-s2-i3 | a plain copy of the body in commit is not caught | `slzero_preview_and_save_leave_no_heap_copy` (save half) | P3 |
| rw163-s2-i3 | the encoded body commit seals is a plain Vec | `slzero_save_encode_leaves_no_heap_copy` | P4 |
| rw163-s2-i3 | the comment overstates `slzero_commit_clone_is_zeroizing_type` | `fix-T-comment` | (prose) |

## 8. Gate

`FIX=design/FIX_sec-rw-slzero-heap-rows.md nix develop .# -c bash scripts/sec-rw-slzero-heap-rows-fix-gate.sh all` (modes `red`, `proof`, `all`; `REPEAT` default 20, `JOBS` default 2). It ends `gate: 0 failure(s)`. What it does not cover is in its header (the windows job, plain `cargo test`, preview_inputs/set_inputs/add_item/delete_item, the rest of CI).

## 9. FOLLOWUPS and status

- design/FOLLOWUPS.md: no line closes and none is filed in this repo (both items are coordinator secret rows).
- Coordinator `status/secret-criticals.md`, after the build merges (proposed text, the coordinator edits): `rw163-s2-i1-record-drop-untested` -> `fixed <sha>: slzero_record_drop_wipes_heap`; `rw163-s2-i3-plain-clone-untested` -> `fixed <sha>: slzero_preview_and_save_leave_no_heap_copy; comment reworded`.

## 10. Not in this FIX

- `preview_inputs`, `set_inputs`, `add_item` and `delete_item` copy the body the same way (`self.body.clone()`, file.rs:626 and through `commit`); the save half of the new row covers `commit`, which `set_inputs`, `add_item` and `delete_item` share, but no plant targets `preview_inputs` and no row calls it.
- Stack residue: the scan reads thread stacks too (they are `rw` mappings); the seal in `commit` left no copy there on the base (after the save, 0).
