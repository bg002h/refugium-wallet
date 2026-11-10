# Whole-diff review s1: save/load v0 P6 (synced-folder warning) + P7 (weak-password warning)

Reviewer: Opus, effort high. Slice: design, threat, supply chain, with executed probes.
Target: rw#100 build/saveload-p6p7 head e654bb6; diff 34b9b5e..d8baf3b. Scratch copy:
/scratch/cache/whole-diff-saveload-p6p7-s1/wt (detached e654bb6), CARGO_TARGET_DIR
/scratch/cache/whole-diff-saveload-p6p7-s1/target. First-round review (not a re-review).

## Executed probes (outputs under /scratch/cache/whole-diff-saveload-p6p7-s1/probe/ and index/)

- Supply chain, checksums: for each of the 10 new crates the Cargo.lock checksum equals the `cksum` the crates.io
  sparse index serves (`curl -sf https://index.crates.io/<prefix>/<name>`), none yanked: bit-set 0.8.0, bit-vec
  0.8.0, deranged 0.5.9, fancy-regex 0.18.0, itertools 0.14.0, num-conv 0.2.2, powerfmt 0.2.1, time 0.3.55,
  time-core 0.1.9, zxcvbn 3.1.1: all MATCH. Highest rust-version among them is 1.88 (time, time-core); the pin is
  1.92.0.
- Build-time code: none of the 10 has a build.rs or `proc-macro = true`; `cargo tree --locked -p zxcvbn -e
  normal,build` shows no build edge. With default-features=false zxcvbn drops derive_builder (proc macro) and
  serde; it still enables time's default (`std`, `alloc`). chrono, wasm-bindgen and web-sys are wasm32-only
  edges (already in the lock). zxcvbn source: no std::fs, std::net or env reads; it reads the clock
  (`time::OffsetDateTime::now_utc()` for REFERENCE_YEAR, `Instant::now()` for calc_time) only.
- Deny: `nix develop .# -c bash scripts/deny.sh` in the scratch copy: rc 0, "advisories ok, bans ok, sources
  ok". Against the newest advisory-db (clone of 2026-11-09 17:13 +0100) the only entries for the 10 crates are
  time RUSTSEC-2020-0071 (patched >= 0.2.23) and RUSTSEC-2026-0009 (patched >= 0.3.47); 0.3.55 is clear of
  both. No vendor/ directory exists in the repo (nothing to cover). deny.sh runs `check advisories bans sources`
  only (no licenses check); pre-existing, not this diff.
- Licenses (read from each crate's Cargo.toml, since deny does not check them): zxcvbn and fancy-regex MIT; the
  other 8 MIT OR Apache-2.0.
- Panic hunt through the real `refugium_view::saveload::model::weak_password` (scratch test
  `tests/zz_s1_probe.rs` in my copy only): 7 named case-folding inputs (U+0130, U+FB01, U+212A, U+1E9E, mixed)
  plus 200,000 random strings of 1 to 40 chars over four pools (l33t/ASCII, case-expanding letters and combining
  marks, emoji/CJK/Arabic/ZWJ, password/date pieces): `PANICS 0` (run1.txt). zxcvbn's `unwrap()` on
  fancy-regex `captures` (matching/mod.rs:417, 421, 437) cannot reach the 1,000,000 backtrack limit because
  zxcvbn scores at most the first 100 chars (lib.rs: `password.chars().take(100)`).
- Logging: zxcvbn 3.1.1 src has no println!/eprintln!/log/tracing/dbg!; save_load.rs's new callbacks log
  nothing. A zxcvbn panic message could quote the password (str slicing panics print the string), but none was
  found.
- Texts: T25, T26, T27 in texts.rs equal the spec's quoted texts in §SL-12/§SL-13 after whitespace folding
  (python check: all three True).
- Never a refusal: `weak_password`, `weak_warning`, `synced_component` and `synced_warning` are referenced only by
  the two new pure callbacks (grep of crates/*/src); Save's `enabled` is unchanged
  (`!save-busy && names-a-file(save-to)`), press_save checks neither.
- Timing (d), the real call, test profile (opt-level 2, debug assertions on; never --release):
  - long pastes (run1.txt): random printable 10,000 chars 23 ms (first call 136 ms, the dictionaries' lazy
    init), 100,000 chars 127 ms; 100,000 `a`, `ab`, dates, qwerty, `password`, l33t, emoji and alphabet
    repeats 5 to 8 ms; 100,000 digits 49 ms. Cost is capped by zxcvbn's own 100-char truncation, not by the
    paste's length.
  - by content at fixed length (run2.txt, 40 strings each): at 100 chars, printable median 60 ms / p90 207 ms /
    max 317 ms; digits+date punctuation (`0-9/-.@$!|`) median 171 ms / p90 379 ms / max 657 ms; at 64 chars
    printable max 201 ms, digit/punct max 207 ms; at 32 chars max 66 ms; at 12 to 20 chars under 17 ms.
  - realistic (run3.txt): 6-word diceware (41) full 7 ms, worst prefix 35 ms; password-manager 32 chars 3 ms;
    64 chars 68 ms; a date/symbol 64-char string 47 ms. Passwords under 12 chars never reach zxcvbn (`||`
    short-circuit).
  - The score runs on the UI thread (a Slint `pure callback`) and save_dialog.slint calls
    `password-warning(save-password)` from two bindings (the `if` condition and the `text`), so each edit
    scores twice.

## Findings

### Critical

None.

### Important

None.

### Minor

- M1 (d, UI-thread cost). crates/mr-gui/ui/round/save_dialog.slint:127-128 with crates/mr-gui/src/save_load.rs:105-110:
  zxcvbn runs on the UI event loop twice per edit of "Password"; measured per call up to 657 ms (100-char
  digit/punctuation password) and 136 ms on the first scored password (dictionary init), so a paste can freeze
  the dialog for about 1.3 s. CLAUDE.md "Known hazards" says long calls run on worker threads. Likelihood
  (Minor): it fails closed (a pause, no wrong text, no lost work, Save still writes) and needs (1) a password of
  about 64 or more characters and (2) one made mostly of digits, dates or punctuation; realistic passwords cost
  under 70 ms per call. Fix direction: score once per edit (one Slint property bound to one call, used by both
  the `if` and the `text`), and consider a worker thread with a generation counter if the pause is felt.
- M2 (a, coverage of the list, product point). §SL-12's list (design/SPEC_gui_save_load_v0.md:450-452) and the
  builder's pinned none for `OneDrive-Work` (build-saveload-p6p7-2.md:35) miss OneDrive on macOS, whose folder is
  `~/Library/CloudStorage/OneDrive-Personal` or `OneDrive-<Org>` (no spaces around the dash), so a holder saving
  there sees no T25. Evidence: GitHub code search for `Library/CloudStorage/OneDrive-` returns many real paths
  (`OneDrive-Personal`, `OneDrive-TheUniversityofManchester`, `OneDrive-Dynatrace`); I could not fetch
  Microsoft's own text, so this is unverified against an authoritative source. macOS is tier 2; Windows'
  `OneDrive` and `OneDrive - <Org>` match. Not a STOP for this PR (the list is decided spec text); route to
  Brian with the candidate addition "or begins `OneDrive-`" (or the macOS File Provider root `CloudStorage`).
- M3 (b, secret handling, follow-up; never gates). Each edit of "Password" copies the text as typed into a probe
  `SaveDialog.password: String` (save_load.rs:107-109) and zxcvbn copies it again (lib.rs
  `password.chars().take(100).collect::<String>()`, lowercased and l33t-substituted tokens, the `Match` tokens
  in `Entropy.sequence`); all are freed without zeroize, so every prefix typed leaves freed heap copies. The
  Slint property and model `String` are already accepted in FOLLOWUPS `saveload-secret-hardening` (P1c); the
  zxcvbn and per-edit probe copies are new. File as an addendum to `saveload-secret-hardening` (Owning phase
  A5b), reproduction: the call path above.

### Nit

- N1. zxcvbn scores only the first 100 chars (zxcvbn-3.1.1 src/lib.rs, "Only evaluate the first 100
  characters"), so a password of 100 weak characters followed by a strong tail shows T26/T27; fails closed
  (an extra warning). §SL-13 could say "zxcvbn 3.1.1's score (its first 100 characters)".
- N2. scripts/deny.sh runs `check advisories bans sources` (no `licenses`); the new crates are all MIT or
  MIT/Apache-2.0, so nothing is missed today; pre-existing, outside the diff.

## Not findings (checked)

- Symlinked folders, relative paths, `~`, a bare file name and a path whose text never names a service give
  no T25: by spec (§SL-12 "reads the path only, never the file system"; SL-E25 "no `~`, `.` or `..` resolved, no
  home folder joined"), not re-litigated. `synced_component` cannot fail or panic (slices at ASCII separators;
  the `OneDrive - ` test compares bytes); a path with no separator gives None as SL-E25 says.
- Length counts Unicode scalar values of the typed text (`chars().count()`), not bytes and not NFKD, as SL-E26
  rules; empty is weak; "Password again" is not scored; user inputs are empty; T26 on Signet, else T27
  (`create::run::NETWORK` is the const `Network::Signet`, the network every Create draft uses).
- `fill(T25, …)` replaces once, so a folder name containing `<…>` text cannot inject a second substitution.
- Settled items (SL-E14 GONE FAIL, mutation gate, architect rulings, filed FOLLOWUPS) not re-reported.

First-round review (not a re-review): 0 of the findings come from a previous round's fix commit.

0 C / 0 I / 3 M / 2 N
