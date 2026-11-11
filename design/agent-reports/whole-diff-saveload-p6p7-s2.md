**⚠ 2 Important: SL-E26's "score as typed, never NFKD" and SL-E25's "busy" have no failing test (planted faults survive); fix patch attached and RED/GREEN-verified.**

# whole-diff-saveload-p6p7-s2 (Sonnet 5.5, effort HIGH): P6/P7 tests-can-fail, run what you print

Target e654bb6 (diff 34b9b5e..d8baf3b), scratch copy `/scratch/cache/whole-diff-saveload-p6p7-s2/wt` (detached e654bb6), own target dir
`/scratch/cache/whole-diff-saveload-p6p7-s2/target`. Plants: `scripts/plant.sh`, `scripts/view-plants.sh`, `scripts/gui-plants.sh`
and the raw logs `plant-<label>.txt`, `view-plants.out` in `/scratch/cache/whole-diff-saveload-p6p7-s2/`.
Baseline (unplanted): `cargo nextest run --locked -j 8 -p refugium-view --test save_file -E 'test(/^(sl6_|sl7_|slp6_|slp7_|slp1_texts_match_spec)/)'` -> 5 passed.

## Plant results, view rows (each: scratch edit in the copy, run the two rows named, revert)

Caught (every row FAILs): threshold 12->11 and 12->13; score <3 -> <2 and <4; `.len()` for `chars().count()`; NFKD scalar count; `||`->`&&`;
user inputs `&[password]`; Signet/else swap; T26 on every network; T26 on Testnet; "Password again" scored; empty password not weak; a message hides T25
(`s-message`) and T26 (`w-message`); file name checked; `/`-only split (rfind and split); last match instead of first; case-sensitive names;
case-sensitive `OneDrive - ` prefix; prefix without its space; substring match; piece trimmed; each of the 11 listed names removed (11/11);
T25, T26, T27 word edits (`slp1_texts_match_spec`).

Survived (every named row PASSES with the fault planted):
- `w-nfkdscore`: `zxcvbn::zxcvbn(&nfkd(password), &[])` instead of the typed text. Both rows PASS. (I-1)
- `w-busy` (`weak_warning` None while `busy`) and `s-busy` (`synced_warning` None while `busy`). All four rows PASS. (I-2)
- `s-const`: `fill(T25, &[("component", "Dropbox")])` (a constant). Both P6 rows PASS. (M-1)
- `s-unicodecase` (`to_lowercase()` compare): PASS, equivalent for every listed name (no listed letter lowercases differently); `s-upper` (`to_uppercase()` compare) FAILs, so the `ſ` row works.

## Plant results, mr-gui rows (`nix develop .# -c cargo nextest run --locked -j 8 -p mr-gui --test save_load_behaviour -E 'test(<row>)'`)

Baseline: `slp6_gui_t25_on_screen` and `slp7_gui_t26_on_screen` PASS (2 passed).
Caught (FAIL): `save_to_warning` callback returns empty; `password_warning` returns empty; `save-to-warning` ignores the typed text (start path); `password-warning` given
`Network::Main` (T27 on screen); T25 colour `Theme.text`; T26 colour `Theme.text`; Save disabled while T25 shows; Save disabled while T26 shows.
Survived:
- `g-w-nowrap` / `g-s-nowrap`: `wrap: word-wrap;` deleted from weak-line / synced-line. Both rows PASS. (M-2)
- `g-w-ifagain` (the `if` reads `save-again`) and `g-w-textagain` (the text reads `save-again`): PASS; the row only ever sets Password and Password again equal when weak. (M-3)
- `g-s-textwrong`: the line's text hard-coded to the T25-for-Dropbox sentence: PASS (the row only types a `Dropbox` path). (M-1, same fix)
- `g-s-ifwrong` (`if save-to != ""` for the line): PASS, but its text is then empty and `text_items` skips empty text; equivalent as seen on screen (an empty Text item), not reported.

"Catches" cells and blockers, planted in `model.rs` / `save_dialog.slint`: Save blocked by a synced path (`save_enabled`, `press_save`, the Slint button) FAILs `sl6_synced_warning` / `slp6_gui_t25_on_screen`;
blocked by a weak password (`save_enabled`, `press_save`, the Slint button) FAILs `sl7_weak_password` / `slp7_gui_t26_on_screen`. So "a block instead of a warning" and "a refusal" are caught.
Texts: T25, T26, T27 each edited by one word: `slp1_texts_match_spec` FAILs (3/3).

Coverage map (`PLAN_gui_save_load_v0-coverage.tsv`): `SL_BASE_REV=9565dc06 FOLLOWUPS=design/FOLLOWUPS.md python3 -I scripts/plan-saveload-check.py --after P7` prints
`coverage: 122 units, every one mapped` and one FAIL, `GONE SL-E14` (the settled ruling; not reported). The map is per unit (paragraph): SL-12 and SL-13 each one line to their three rows plus
SL-E25 / SL-E26; the SL-16 line for the architect's ruling maps to `SL-E25,SL-E26,slp6_sync_component_list,slp7_weak_rule`. Sentence by sentence, every SL-E25 / SL-E26 clause has a failing test except
two: "the zxcvbn score ... of the field's text as typed (never its NFKD form)" (I-1) and "T25 shows whatever else the dialog shows (busy ...)" (I-2).

## Findings

### Important

**I-1. SL-E26's "score ... as typed (never its NFKD form)" has no failing test.**
`crates/refugium-view/tests/save_file.rs:4105` (`slp7_weak_rule`) only pins the NFKD rule for the length (`\u{e9}Q7#vK9!pZ2`). Planted `weak_password` scoring `nfkd(password)`
(`zxcvbn::zxcvbn(&unicode_normalization::UnicodeNormalization::nfkd(password).collect::<String>(), &[])` at `model.rs:208`): `sl7_weak_password` PASS, `slp7_weak_rule` PASS, `slp1_texts_match_spec` n/a.
The spec sentence (SPEC SL-E26) and the plan row ("bytes or NFKD scalars counted for length") leave the score half of the sentence unchecked, and the mutation tool cannot plant it. A real input separates the two:
fullwidth `ｃｏｒｒｅｃｔｈｏｒｓｅ` scores 4 as typed and its NFKD form `correcthorse` scores 2 (measured with zxcvbn 3.1.1, scratch crate `/scratch/cache/whole-diff-saveload-p6p7-s2/zx`).
Fix: in `slp7_weak_rule`, after `assert!(!weak_password("QQ7#vK9!pZ2x"));` add
```
    // The score is of the text as typed too (SL-E26): fullwidth `correcthorse` is 12 scalars
    // and scores 4 as typed, but its NFKD form is `correcthorse`, which scores 2.
    assert!(!weak_password("ｃｏｒｒｅｃｔｈｏｒｓｅ"));
```
RED row, run as printed: scratch edit `model.rs` `zxcvbn::zxcvbn(password, &[])` -> the NFKD form above, then
`cargo nextest run --locked -j 8 -p refugium-view --test save_file -E 'test(/^(sl6_synced_warning|sl7_weak_password|slp7_weak_rule)$/)'` ->
`FAIL slp7_weak_rule` (`save_file.rs:4128:5: assertion failed: !weak_password("ｃｏｒｒｅｃｔｈｏｒｓｅ")`); unplanted: 5 passed (`-E 'test(/^(sl6_|sl7_|slp6_|slp7_|slp1_texts_match_spec)/)'`).

**I-2. SL-E25's "T25 shows whatever else the dialog shows (busy, a message)" and the Names block's "Neither depends on `busy` or `message`" are tested for the message only.**
`save_file.rs:3936` (`sl6_synced_warning`) and `:4059` (`sl7_weak_password`) never read the warnings while `busy` (between `press_save` and `finish`).
Planted `synced_warning` = `synced_component(&self.path).filter(|_| !self.busy).map(..)` (`model.rs:285`) and `weak_warning` = `(!self.busy && weak_password(&self.password)).then_some(..)` (`model.rs:290`):
all four P6/P7 view rows PASS for each. The GUI rows cannot see it either: the Slint callbacks build a fresh probe `SaveDialog` (`save_load.rs:100-110`), so `busy` is never set there.
Fix: in `sl6_synced_warning` right after `let job = d.press_save(&svc, vec![5; 9]).expect("the checks pass");` add
```
    // A running save hides nothing (SL-E25 "busy").
    assert!(d.busy());
    assert!(d.synced_warning().is_some(), "busy hid T25");
```
and in `sl7_weak_password` right after `let job = d.press_save(&svc, vec![3; 9]).expect("the checks pass");` add
```
    // A running save hides nothing.
    assert!(d.busy());
    assert_eq!(
        d.weak_warning(Network::Signet),
        Some(texts::T26),
        "busy hid T26"
    );
```
RED rows, run as printed (same command as I-1 with the plant): `FAIL sl6_synced_warning` (`save_file.rs:3964:5: busy hid T25`); `FAIL sl7_weak_password` (`save_file.rs:4087:5: ... busy hid T26`).

### Minor

- **M-1. The T25 component is only ever `Dropbox` at the dialog and GUI level.** Planted `fill(T25, &[("component", "Dropbox")])` (`model.rs:285`): both P6 view rows PASS; planted Slint `text:` hard-coded to the Dropbox sentence: `slp6_gui_t25_on_screen` PASS. Fix is in the patch below (an `OneDrive - Work` dialog assertion and a long `OneDrive - ...` folder in the GUI row); RED: `FAIL sl6_synced_warning` (`save_file.rs:3954:5`), `FAIL slp6_gui_t25_on_screen` (`save_load_behaviour.rs:915:10: T25 names the typed component`).
- **M-2. `wrap: word-wrap;` is untested.** Deleted from the synced-line: `slp6_gui_t25_on_screen` PASS (at the 672 px dialog width T26 fits on one 19 px line, T25 for `Dropbox` too, and T27 never shows because mr-gui passes Signet). A long folder name then runs off the dialog. The patch's long-component assertion (`wrapped.rect.3 > t25.rect.3`) goes RED: `T25 did not wrap: (265.0, 19903.5, 672.0, 19.0)`. The weak-line's `wrap` cannot be observed until a mainnet dialog shows T27 (P4/later); note it there.
- **M-3. The GUI never separates "Password" from "Password again".** The `if` or the `text` of the weak-line reading `save-again` instead of `save-password`: both PASS, the row always sets the two equal when weak. Patch adds a weak Password beside a strong Password again; RED: `FAIL slp7_gui_t26_on_screen` (`save_load_behaviour.rs:963:5: T26 follows Password again`) for both plants.
- **M-4. The plan's "Catches" cell for `sl7_weak_password` is not what the row catches.** `design/PLAN_gui_save_load_v0.md` P7 table: "a 12-character password with score 2 passing"; the row uses `abcd1234` (8 characters). Planted `< 3` -> `< 2`: `sl7_weak_password` PASS, only `slp7_weak_rule` FAILs. Fix wording: "a weak password refused, or the warning missing for an 8-character or empty password" (what the row does catch: `b-press-weak`, `b-enabled-weak` and `w-emptyok` all FAIL it).
- **M-5. zxcvbn runs on the UI thread twice per keystroke (`if` and `text` bindings) and is slow for long passwords.** zxcvbn 3.1.1, scratch crate, machine at load average ~37 so read as upper bounds: random printable, median/max of 8: 32 chars 0.6/1.9 ms, 64 chars 5/8 ms, 100 chars 42/73 ms, 128 chars 107/187 ms (release); dev profile (opt 2, debug assertions) 100 chars 100/197 ms, 128 chars 490 ms/1.3 s; first call 11-15 ms. A pasted 100+ character password stalls the dialog for a noticeable fraction of a second per evaluation. Holder-visible only for long pastes; fail-safe. File as a FOLLOWUP (cache the last (password, result) in the bridge, or score on a worker thread); not a gate.
- **M-6 (equivalents, no action).** `to_lowercase()` for `eq_ignore_ascii_case` is equivalent for the listed names (`s-unicodecase` PASS); `if save-to != ""` for the synced-line is equivalent on screen (empty `Text`, skipped by `text_items`).

### Nit

- N-1. `save_load_behaviour.rs:914` and `:958`: the message `"the Save dialog stays open"` is on `assert!(!has_field(..))`, which asserts the dialog is closed (copied from the existing line 305). Reword to `"the Save dialog closed"`.

## The fix as one patch

`/scratch/cache/whole-diff-saveload-p6p7-s2/whole-diff-saveload-p6p7-s2-tests.patch` (86 lines; tests only, `cargo fmt --all -- --check` clean, `git apply --check` clean on e654bb6). Apply with `git apply`.
Verified with the patch applied and nothing planted: all of `refugium-view --test save_file` 92 passed, `nix develop .# -c cargo nextest run --locked -j 8 -p mr-gui --test save_load_behaviour -E 'test(/^slp[67]_gui_/)'` 2 passed; each of the eight plants above FAILs the named row with the patch applied (logs `plant-fx-*.txt`).

## Notes

- Not a re-review: no previous round's fix commit. All findings are against the GREEN P6 / P7 commits (b86d5d87, d8baf3b7) written by the build-saveload-p6p7-2 agent (Sonnet per its report; effort not stated there). 0 C / 2 I / 5 M / 1 N from them.
- Scratch only: edits were in `/scratch/cache/whole-diff-saveload-p6p7-s2/wt` (detached e654bb6, now carrying the test patch uncommitted); the target worktree was not touched beyond this report (untracked, uncommitted). Nothing pushed.
- Not covered here (s1's slice or settled): supply chain / `cargo deny`, design and threat, the SL-E14 gate FAIL, the mutation gate (22/22 caught).
- Machine state: the zxcvbn timings were taken at load average ~37 from other sessions; read them as upper bounds.

0 C / 2 I / 5 M / 1 N
