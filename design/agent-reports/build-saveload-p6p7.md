**⚠ STOP before RED P6: the plan names no API for the warnings, and the spec leaves several points undecided. No code, no commit, no push, no PR.**

# build-saveload-p6p7 report

Worktree /scratch/cache/build-saveload-p6p7/wt, branch build/saveload-p6p7 at 34b9b5ebf33821a68c013be17cac016613cc2131, clean. Read: the brief, plan (Names, STOP and report, Implementer protocol, P6, P7, rows, Filters, Crates, Dispositions, gate), spec SL-12, SL-13, SL-E2, SL-14 rows, FOLLOWUPS, lessons file.

## Why STOP (plan "STOP and report": "A stub cannot be written because an item's signature is not in Names"; spec lacks a needed decision)

The RED commit needs compiling stubs and tests named by row. Nothing in "Names" or the P6/P7 sections fixes these, and the code at the base has no precedent (grep of crates/refugium-view/src/saveload and crates/mr-gui for sync, weak, zxcvbn, network: nothing).

1. Pure sync check, P6: no function name, module path, or signature. The plan says only "`saveload/model.rs` component check" and "the pure path check". Row `slp6_sync_component_list` must call it directly (a view row); `sl6_synced_warning` could use the dialog instead.
2. SaveDialog accessors, P6/P7: no name or type for how the dialog exposes T25, the component it fills, T26 or T27 (existing pattern is `path()`, `message()`, `save_reason()`; is the warning a new `fn` such as a `warning`, one per warning or one combined, `Option<&str>` or `Option<String>`?). Rows `sl6_synced_warning`, `sl7_weak_password` and `slp7_weak_rule` all call it.
3. Network, P7: T26 is for Signet and T27 for mainnet, and `slp7_weak_rule` asserts "T26 on Signet and T27 on mainnet". The saveload model and `SaveServices` have no network concept (drafts are Signet-only, D-6). Plan and spec do not say how a mainnet Save dialog is made (a `SaveDialog::new` parameter, a `SaveServices` field, a setter, or a pure function of a network argument) or what type carries it.
4. Slint names, P6/P7 gui rows: no property, callback or element ids for the T25 line (amber, under "Save to") or the T26 line (under the password fields). Names lists ids for `save-button`, `open-button`, `header-save`, `kit-notes-save` only; `tests/common` helpers need an id to read the text and colour.
5. Texts constants: `T25`, `T26`, `T27` follow the `T<n>` rule, but "Names" says texts.rs holds T1..T28 and the file today stops at T21/T29; adding T22..T28 is P3/P5 work being built in parallel (merge conflict risk in texts.rs) and T25 has a `<component>` placeholder using `fill`. Adding T25..T27 only is probably intended but is not stated.

Spec edge cases undecided (SL-12/SL-13 are the only text; the brief and plan add none):

6. SL-12: which components count as "folder component"? Is the last component (the file name) excluded? Does the path split on both `/` and `\` on every platform, or only the platform separator? What of a leading `~`, an empty component, `.`/`..`, a trailing separator, a relative path, or a Windows drive prefix? The row says "the file system is never read", so symlinks and `~` expansion are not applied; the spec does not say so for `~`.
7. SL-12: T25's `<component>`: the path's own spelling of the matching component or the listed name? When several components match, the first, the last, or the nearest to the file?
8. SL-12: does the warning show while the path field is empty, or when the dialog's path is the start path (the default app-data folder)? Is it shown while busy, or after a failed save?
9. SL-13: does zxcvbn score the NFKD-normalised password or the typed text? Is the empty password weak with T26 shown (the row says "empty is weak") even though the dialog's Save is disabled for it? Which user inputs, if any, go to zxcvbn (none is assumed)? Is the 12-character rule counted on the typed text or the normalised text (they differ for compatibility characters)?
10. SL-13: do T26/T27 show while the password field is empty and the dialog is first opened (it would warn before the holder types)?
11. D-11: the pair of passwords needs the crate's version, which depends on `bash scripts/deny.sh` passing for `zxcvbn` first; not run yet because no group can start.

None of these is a model-id, secret or build-environment question; all are product or naming points the implementer may not choose.

## Follow-up sweep (read, no change made)

Owned to P6/P7: only the P7 part of `saveload-crates` (FOLLOWUPS `## saveload-crates`: zxcvbn remains owed, closed by P7's GREEN after `bash scripts/deny.sh`). `saveload-plan-r1-m9` says "fold with P6, P7 and P2" but its Owning phase is P1d and the plan disposes it `apply P1d`; not mine. No other entry names P6 or P7.

## Not run

No gate mode, no deny.sh, no mutation gate, no CI; nothing was built. P3 overlap: P6 and P7 touch `saveload/model.rs` and `texts.rs` and `tests/save_file.rs` and `save_load_behaviour.rs`, which the parallel P3 build also edits; item 5 is the only one needing P3's code.

## What would unblock

A short architect ruling or plan fold giving: items 1-4 (names and types), item 3's mechanism, items 6-10 (edge cases), and item 5's constants scope. Then the build can start at RED P6.

Counts: 0 Critical, 1 Important (STOP, build blocked), 0 Minor; 0 commits, 0 pushes, 0 PRs.
