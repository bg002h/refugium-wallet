# SPEC: Studio factory phase 0 (the mr-gui split and the three edit zones)

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-20. Status: draft for review; the four STOP items are decided (SP-14). Branch `spec/studio-factory-p0` from origin/main bc15dcf5.

**Revisions read.** Wallet: origin/main `bc15dcf5` (cites `rw:<path>:<line>@bc15dcf5`). Studio: branch
`studio/screens-p3` at `3cae2d6f` of this same repository (Studio is not on main; cites
`rw:studio/<path>:<line>@3cae2d6f`; that branch is local to the coordinator's clone, not on origin). Every cite, test name and
count in this spec is re-checked by `scripts/spec-gate-studio-p0.sh` (SP-16).

**Decided by Brian (binding; coordinator memory `studio-factory-brainstorm-1220`, rounds 1-4, and
`studio-screens-design-1220`).** Phase 0 splits mr-gui in the wallet repo before any Studio repo exists. Three zones:
*Free* (skin, theme, art, layout, ordinary words, Your screens: no warning); *Warned* (routing, the Route list and
router, funds-screen words, hiding a warning, mr-gui behaviour glue: "are you sure?", overridable, every override on
Review, in the build report and in the work order); *Core* (key derivation, signing, PSBT, addresses, amount and fee
maths in refugium-view's funds logic and refugium-node: Studio never edits it and writes a core work order instead).
Your screens: a skin-side registry by default; wiring one into the real flow edits Route and the router as a Warned
edit. Override: anyone, human or agent, with the reason recorded. "The split's job is to let Studio know a file's zone
from code, not a word guess."

**Out of this spec.** The tiny fixture base and the Studio repo (phases P2, P3 of the synthesis), the licence files,
moving Studio's sample data and the `[patch.crates-io]` copy out of `studio/` (they stay where they are until P3,
SP-7.3), the per-screen Rust model types of the recon's step 3 (not needed for zones: SP-2.4 zones the glue by file).

## SP-1 The rule: nothing holder-visible changes

P0 changes where files live and what Studio may do. A wallet built from the P0 head shows the same screens, the same
words, in the same places, and behaves the same, as one built from bc15dcf5. It is proven by these existing suites, run
unchanged except for the path edits listed in SP-11:

1. `cargo nextest run --locked --workspace --exclude mr-gui-ui` (CI job `linux`), which holds the mr-gui test binary
   `gui_tests` (rw:crates/mr-gui/tests/all.rs@bc15dcf5, 65 modules) with the golden pictures
   (test:crates/mr-gui/tests/screenshots.rs::screens_match_their_goldens_at_scale_1@bc15dcf5,
   test:crates/mr-gui/tests/screenshots.rs::screens_match_their_goldens_at_scale_1_5@bc15dcf5,
   test:crates/mr-gui/tests/screenshots.rs::screens_match_their_goldens_at_scale_2@bc15dcf5; 117 files in
   `crates/mr-gui/tests/goldens`), the fonts suite (rw:crates/mr-gui/tests/fonts.rs@bc15dcf5), `zero_free_residue`,
   and every refugium-view and refugium-node test.
2. The CI jobs `clippy`, `clippy-windows-gnu`, `windows`, `policy`, `regtest`, `recovery`
   (rw:.github/workflows/ci.yml:223@bc15dcf5 and on), and `scripts/xvfb-tests.sh`.
3. Two new P0 checks (SP-13 B-12): no file under `crates/mr-gui/tests/goldens` changes, and the multiset of Rust
   string literal values in `crates/refugium-view/src`, `crates/refugium-words/src` and `crates/refugium-bridge/src`
   at the P0 head equals that of `crates/refugium-view/src` at bc15dcf5.

## SP-2 The crates after P0

| Crate | Directory | Holds | Direct normal dependencies (exactly) | Default zone |
|---|---|---|---|---|
| `mr-gui-ui` (the skin; name kept, Brian's opt-level ruling names it) | `crates/mr-gui-ui` | `ui/` (moved in), `build.rs`, `src/lib.rs` | `slint` | Free |
| `refugium-words` (new) | `crates/refugium-words` | the words moved out of the 10 `texts.rs` files and `variants::BUTTON_LABEL` | none | Free |
| `refugium-bridge` (new) | `crates/refugium-bridge` | `route.rs` (moved from refugium-view) | `refugium-words` | Warned |
| `mr-gui` (the glue; stays) | `crates/mr-gui` | `src/` (43 files), `build.rs`, `tests/`, `examples/` | unchanged | Warned |
| `refugium-view` (core) | `crates/refugium-view` | everything else it holds today | today's plus `refugium-words`, `refugium-bridge` | Core |
| `refugium-node` (core) | `crates/refugium-node` | unchanged | unchanged | Core |

Dependency directions: the skin depends on no wallet crate; `refugium-words` depends on nothing; `refugium-bridge`
on `refugium-words` only; `refugium-view` on both; `mr-gui` reaches both only through refugium-view's re-exports (no
new direct dependency). The zone check's `manifest` stage (SP-8) compares the lists of the crates named in `[deps]`
(SP-7.1) with `cargo metadata`; a crate not named there is not checked.

### SP-2.1 The skin: `crates/mr-gui/ui` moves to `crates/mr-gui-ui/ui`

`git mv crates/mr-gui/ui crates/mr-gui-ui/ui`, all 55 files: the 40 `.slint` files (app, appearance, bridge, help,
intro, message, pages, palettes, rail, shell, start, theme, wallet, widgets; dashboard/{dashboard, edge-bar,
epoch-register, grid, lock-symbol, presentations, refuge-label, station-map, wallet-entry}; round/{action, balance,
create, harness, kit_readback, modal, node, overview, parts, receive_picker, restore, save_dialog, send,
sitting_diagram}; screens/placeholder; wizard/{create, parts}), `fonts/` (9 ttf, LICENSE-Liberation, OFL-Cinzel.txt,
OFL-IBMPlex.txt) and `img/` (logo.png, refugium-before-sitting-plates.png and .svg). No byte of a moved file changes.
`crates/mr-gui-ui/build.rs` line 30 (rw:crates/mr-gui-ui/build.rs:30@bc15dcf5) becomes `let entry = "ui/app.slint";`
and its module comment says the sources are in `crates/mr-gui-ui/ui`; the comment of
rw:crates/mr-gui-ui/src/lib.rs:1-2@bc15dcf5 the same. `crates/mr-gui/ui` and `crates/mr-gui-ui/ui` are at the same
depth, so every relative path inside a `.slint` file (imports, `@image-url`) stays as it is. Two new files are added,
`ui/yours/host.slint` and `ui/yours/nav.slint` (SP-6).

### SP-2.2 The words: `crates/refugium-words`

Files (each `pub mod` in `src/lib.rs`, in this order):

| refugium-words file | from | zone |
|---|---|---|
| `src/shell.rs` | rw:crates/refugium-view/src/texts.rs@bc15dcf5 | Free |
| `src/balance.rs` | rw:crates/refugium-view/src/balance/texts.rs@bc15dcf5 | Warned (funds-words) |
| `src/create.rs` | rw:crates/refugium-view/src/create/texts.rs@bc15dcf5 | Warned (funds-words) |
| `src/dashboard.rs` | rw:crates/refugium-view/src/dashboard/texts.rs@bc15dcf5 | Warned (funds-words) |
| `src/grid.rs` | rw:crates/refugium-view/src/dashboard/grid/texts.rs@bc15dcf5 | Warned (funds-words) |
| `src/restore.rs` | rw:crates/refugium-view/src/restore/texts.rs@bc15dcf5 | Warned (funds-words) |
| `src/saveload.rs` | rw:crates/refugium-view/src/saveload/texts.rs@bc15dcf5 | Warned (funds-words) |
| `src/send.rs` | rw:crates/refugium-view/src/send/texts.rs@bc15dcf5 | Warned (funds-words) |
| `src/wallet.rs` | rw:crates/refugium-view/src/wallet/texts.rs@bc15dcf5 | Warned (funds-words) |
| `src/wizard.rs` | rw:crates/refugium-view/src/wizard/texts.rs@bc15dcf5 | Free |
| `src/variants.rs` | `BUTTON_LABEL`, rw:crates/refugium-view/src/variants.rs:19@bc15dcf5; after B-18 also the words of the files with no words file of their own | Warned (funds-words) |
| `src/lib.rs` | new: the `pub mod` lines | Core |

The move rule (mechanical; the builder applies it item by item and lists moved and kept items by name in the build
report): an item of a `texts.rs` file moves, with its doc comment and attributes, if and only if it is a `const`,
`static` or `fn` whose signature and body name no path beginning `crate::`, `super::` or `self::` and no item defined in the file or brought
into it by `use` (other than an item that also moves) and no crate other than `std`/`core`/`alloc`. An item this rule would move still stays when one of its literals fails SP-2.7's words test; the build report lists
it with the test's marker. Everything
else stays where it is: in particular every
`fn` that names a refugium-view type, `sbtc` or `fee_string` (rw:crates/refugium-view/src/send/texts.rs@bc15dcf5 uses
both), and every `#[cfg(test)]` module. Moved items keep their names and values and become `pub`. Each of the 10
`texts.rs` files keeps its place and gains, as its first item after the module comment,
`pub use refugium_words::<file>::*;`, so that every path `refugium_view::...::texts::NAME` that compiles at bc15dcf5
compiles after. `variants.rs:19` becomes `pub use refugium_words::variants::BUTTON_LABEL;`.

Size, measured with Studio's own Rust text index (rw:studio/engine/src/rust_text.rs:69@3cae2d6f) on bc15dcf5: the 10
files total 3,867 lines and hold 1,499 string literals, 668 of them the whole value of a constant (the movable part, before SP-2.7's kept kinds are taken out)
and 831 inside functions (moved only where the rule allows).

`crates/refugium-words/Cargo.toml` carries `[lints.clippy] unwrap_used = "deny"`, `expect_used = "deny"` (the
policy job's rw:scripts/check-unwrap-deny.sh:61-69@bc15dcf5 requires both of every crate but mr-gui and mr-gui-ui).

### SP-2.3 The bridge: `crates/refugium-bridge`

`git mv crates/refugium-view/src/route.rs crates/refugium-bridge/src/route.rs`. One line changes: the `MoveIn` label
(rw:crates/refugium-view/src/route.rs:142@bc15dcf5) reads `refugium_words::variants::BUTTON_LABEL`. `src/lib.rs` holds
`pub mod route;`. refugium-view's `pub mod route;` (rw:crates/refugium-view/src/lib.rs:30@bc15dcf5) becomes
`pub use refugium_bridge::route;`, so `crate::route::Route` and `refugium_view::route::Route` keep working in
refugium-view, mr-gui and their tests. Same lints table as SP-2.2. Zones: `src/route.rs` Warned (route), `src/lib.rs`
Core.

### SP-2.4 The glue: `crates/mr-gui`

`src/` keeps its 43 files (20,094 lines). They are Warned (Brian: "mr-gui behaviour glue"), except 10 files that are
Core because each exists to keep a secret, the network or a check safe (STOP-3, decided): `main.rs` (installs the
zero-on-free allocator, rw:crates/mr-gui/src/main.rs:10-12@bc15dcf5), `zero_free.rs`, `child.rs` (the panic hook that
never writes the payload, and core dumps off, rw:crates/mr-gui/src/child.rs:20-36@bc15dcf5,
rw:crates/mr-gui/src/child.rs:177-183@bc15dcf5), `protocol.rs`, `diagnostics.rs` (no log file, wallet data redacted,
rw:crates/mr-gui/src/diagnostics.rs:1-3@bc15dcf5), `clipboard.rs` (copies kept out of clipboard history),
`launcher.rs` (nothing persisted; the child's environment and shader caches,
rw:crates/mr-gui/src/launcher.rs:318-353@bc15dcf5), `args.rs` (the networks the app accepts,
rw:crates/mr-gui/src/args.rs:89-96@bc15dcf5), `test_hooks.rs` (fault injection, off in a release build) and
`kit_readback/model.rs` (the readback comparison). Four Warned files that hold a password, a passphrase or a
`Zeroizing` value have the Warned kind `secret`: `save_load.rs`, `create_round.rs`, `round_fields.rs` and
`restore_round/public_scan.rs`. The other 29 files (`worker.rs` and `libcheck.rs` among them) have the kind `glue`.
`build.rs`, `Cargo.toml`, `tests/` and `examples/` are Core (Studio never edits them). The recon's classification
(rw-side facts re-measured: 43 files; the files naming refugium_node or mr_codec are args, balance_round, child,
create_round, create_round/sitting_map, create_round/sitting, kit_readback/model, launcher, message_child,
node_screen, restore_round, restore_round/saved_kits, screenshot, test_hooks, worker) is kept for reference only:
it does not change a zone.

### SP-2.5 The core: `crates/refugium-view`, `crates/refugium-node`

Unchanged except: `route.rs` leaves (SP-2.3), the moved items leave the 10 `texts.rs` files (SP-2.2), the two
re-export lines, and `Cargo.toml` gains the two path dependencies. Every wallet-safety invariant of the repository's
CLAUDE.md is untouched because no logic moves.

### SP-2.6 Other files the move touches

- `Cargo.toml`: `members` gains `crates/refugium-words` and `crates/refugium-bridge`
  (rw:Cargo.toml:3@bc15dcf5); `[workspace.dependencies]` gains both as path dependencies.
- `flake.nix:48` (rw:flake.nix:48@bc15dcf5): `./crates/mr-gui/ui` becomes `./crates/mr-gui-ui/ui`.
- `scripts/dev-live-preview.sh:2` (rw:scripts/dev-live-preview.sh:2@bc15dcf5): the comment names `crates/mr-gui-ui/ui`;
  the script's commands are checked for the old path by the builder (none at bc15dcf5 beyond the comment).
- `ci/run-decision.sh:184` (rw:ci/run-decision.sh:184@bc15dcf5): the comment names `crates/mr-gui-ui/ui/...`.
- `studio/engine/tests/real_source.rs` (Studio branch): its `project()` copies the new directories (SP-11.2).
- Design documents and agent reports that name `crates/mr-gui/ui` are not edited (they record history).

### SP-2.7 Words left in Core files (STOP-1, decided)

After the move rule, Studio's Rust text index (rw:studio/engine/src/rust_text.rs:14@3cae2d6f) still finds literals in
Core paths. At bc15dcf5: 2,025 in `crates/refugium-view/src` outside the `texts.rs` files and the fixtures, at most 831
inside `texts.rs` functions, and 310 in the fixtures (`fixtures.rs`, `fixtures/wizard.rs`, `dashboard/fixtures.rs`).
Studio never edits a Core path, not even one literal: the index also finds descriptor templates
(rw:crates/refugium-view/src/create/menu/derive.rs:183@bc15dcf5), derivation paths
(rw:crates/refugium-view/src/create/phone.rs:920@bc15dcf5), chain names (rw:crates/refugium-view/src/network.rs:60@bc15dcf5)
and printed commands (rw:crates/refugium-view/src/create/mod.rs:771@bc15dcf5), and a changed one is a wrong address or
a command that fails as printed.

Until the words move, a words edit that reaches a Core path is refused with a core work order (SP-4.4): that order is
the path for each such word. P0 then moves the words out (B-18, its own PR after B-1 to B-17; P0 is not done until it
merges). Every literal the index finds in `crates/refugium-view/src` outside the fixtures either moves into the
refugium-words file of its module (`create/**` to `create.rs`, `dashboard/grid/**` to `grid.rs`, and so on for balance, dashboard, restore, saveload, send, wallet and wizard;
every other file, `action/**`, `variants.rs`, `node.rs`, `profile.rs`, `mr_panel.rs`, `field_guard.rs`, `app.rs` and `bin/**` among them, to
`variants.rs`, which is Warned; B-18 adds nothing to `shell.rs`), as a
`pub const`, or, for a format string, as a `pub fn` whose arguments are `&str` or `impl std::fmt::Display` (so it obeys
the move rule), the Core file calling it; or it stays, listed in the build report with the marker of the words test below that
keeps it. A moved word takes the zone of its refugium-words file
(SP-2.2), so a word on a funds screen becomes Warned. The fixtures stay Core (sample data the tests assert on). The Core files of `crates/mr-gui/src` keep their words: a words edit there gets a
core work order. SP-1
holds after B-18: the literal multiset of item 3 counts the three crates together, and no golden picture changes.

The words test (mechanical; `scripts/p0-invariants.sh words` applies it, never a judgement). A literal moves (at W2 by
the move rule, at B-18 as above) only when it is words: when none of these markers applies, tested in this order on
its source text with every `{...}` format hole removed. `path`: a derivation path (`m/`, or digits then `h/` or `'/`).
`script`: a descriptor or script fragment name directly followed by `(` (`wsh(`, `pk(`, `after(` ...). `chain`: the
whole literal is a chain or network name. `command`: an option (`-x`, `--x`) at the start or after a space, a program
of the toolkit or Core (`mnemonic`, `mr`, `md`, `mk`, `mr-gui`, `mr-studio`, `bitcoin-cli`, `bitcoind`) followed by an
option, or a first word joined by `-` (`delta-blocks 52560`). `file`: a URL, a file extension, or HTML markup. `key`: a
whole `<...>` placeholder, or words joined by `_`. `id`: the whole literal is an id of capitals, digits and `-`
(`T-GR-01`) or a spec section (`§8 step 2`). `token`: no space and not one capitalized word. `list`: one of two or more literals in an array or tuple.
`compared`: next to a comparison, a match arm, an attribute or a lookup call on its line (for a literal that begins its line, also at the end of the line before), or the whole value of a
`const` or `static` whose name appears so in `crates/*/src`. `record`: a text the program writes and reads back: with its holes removed and trimmed it
starts with the text (6 characters or more, with a lowercase letter) that a `strip_prefix(` or `starts_with(` anywhere in `crates/*/src` takes, as a
literal or by a constant's name; or it is the format string of a `format!` or `concat!` that is itself compared or looked up; or it has no letter
outside its holes; or the comment `// not words: <who reads it>` stands at the end of its line or alone on the line before. Whoever
moves or writes a text that a program reads (a file format, a `find` through a variable, a date pattern, another program's input) sets
that comment, because the patterns above cannot see every reader. The exact patterns are the plan's; a kept literal costs
a core work order, a moved command or key a wrong result, so the test errs towards keeping. The PR of W2 and of W6
lists every literal moved into `shell.rs` or `wizard.rs` (Free); its class B reviewer reads each, and one the program
reads is a STOP that adds a marker here. A placeholder that `fill` replaces (a `<`, a letter, then any characters but
`<` up to the next `>`) does not make its literal read: in every Rust literal Studio's index takes it as a filled-in
value, as it takes `{name}`, so an edit that drops or repeats it is refused (`The app fills in {n} here, so it has to
stay in the text. Nothing was changed.`).

## SP-3 The zone map

### SP-3.1 How Studio knows a path's zone

A path is project-relative (`crates/mr-gui-ui/ui/round/send.slint`). A path given to `zone`, `confirm` or `revert-path` is first made plain:
empty and `.` parts are dropped and `..` takes away the part before it; an absolute path, or one that leaves the project, is refused with
`<path> is not a file of this project.` and exit 1. Lookup, records and printed text use the plain path. Its zone is found in this order, from
`studio-base.toml` (SP-7) read at the project's base commit (SP-3.5):

1. The `[[zone]]` entries, in file order: the first entry whose `glob` matches the whole path gives the zone (and, for
   Warned, the kind). In a glob `*` matches any characters but `/`, `**` matches any characters including `/`.
2. Else the `[crates]` table: the entry whose key is the longest directory that is a prefix of the path (followed by
   `/`) gives the zone; a `warned` zone from this table has the kind `glue`.
3. Else Core. Anything the manifest does not name is Core.

The manifest is refused (`manifest` stage, SP-8) when a `[[zone]]` entry that matches any path tracked at the manifest's revision under a directory
whose `[crates]` zone is `core` gives a zone other than `core`, when a workspace member's directory is not a key of
`[crates]`, when a key of `[crates]` is not a workspace member's directory, when a key of `[deps]` is not a workspace
member's crate name, or when a crate's direct normal dependencies differ from its `[deps]` list (a crate with no `[deps]` entry is not checked).

### SP-3.2 Construct rules inside `.slint` files

A `.slint` file under `ui.dir` whose path zone is Free still holds Warned constructs. The engine and the zone check
extract them the same way, after removing `//` and `/* */` comments (a `//` or `/*` inside a string literal is not a comment), from the file before and after the change; a
construct whose extraction differs is a Warned change of that file:

- **C1 (kind `route`)**: the text of the `enum Route { ... }` block, whitespace runs folded to one space.
- **C2 (kind `bridge`)**: the text of each `global <Name>Bridge { ... }` block, and of each `struct <Name> { ... }` block
  whose `<Name>` appears inside any `global <Name>Bridge` block of the before or after file set; whitespace folded.
- **C3 (kind `bridge`)**: the multiset of tokens `<Name>Bridge.<member>` (member: lowercase letters, digits, `-`),
  except the token `ShellBridge.navigate` and, in a file under `ui.yours_dir`, the tokens `RoundBridge.<member>` whose member is
  in `[funds] guard_callbacks` (the typing guards every input field carries: on a screen of yours they are no wallet data).
- **C4 (kind `router`)**: the multiset of tokens `Route.<name>` that are not the first argument of a call to
  `navigate(`, `leave(` or `open(`.
- **C5 (kind `funds-words`)**: only in the files of `[funds] files` (SP-7): the multiset of string literal values,
  except the path of an `import`, a literal that is the whole argument of `@image-url(`, and a literal that is the whole argument of `YourScreens.open(`.

Measured at bc15dcf5 over the 40 files, comments removed: 15 `global *Bridge` blocks
(rw:crates/mr-gui/ui/bridge.slint:122@bc15dcf5, rw:crates/mr-gui/ui/round/create.slint:545@bc15dcf5 and 13 more,
recon section 1), 99 `struct` declarations, 2,779 `<Name>Bridge.<member>` tokens and 94 `Route.<name>` tokens
(2,785 and 96 with comments).

What this makes Free in a Free file: style, layout, art, moving and hiding parts (a hide wraps the element in
`if false /* studio-hidden */:` or `false && (...)`, rw:studio/engine/src/ops.rs:1913-1917@3cae2d6f, so no token goes
away), words outside the funds files, and wiring a button that only navigated (`ShellBridge.navigate(Route.a)` to
`Route.b`, or to a screen of yours). What it makes Warned: a changed Route enum, a changed bridge declaration, a part
whose wallet data or wallet call is removed or added (C3 when the part names the bridge member itself, SP-3.3 when a
button hands the work on: "a button that did real work now only opens a screen"), a changed screen condition (C4), and changed words in a funds file (C5).

**Hand edits (kind `hand`).** C1-C5 and SP-3.3 judge Studio's own edits, and for those they are enough: every Studio
verb moves, hides, adds or deletes whole parts, or changes one handler or one literal, so no verb moves a wallet call,
wallet data or a funds word from one part to another, or rewords or hides a warning, without changing C3, C5 or an
SP-3.3 test. A change made outside Studio can do each of these with every multiset unchanged (moving
`SendBridge.broadcast()` from one button to another; rewording `TICK_OVERWRITE_FAILED` in a Free words file), so it is
judged as a whole. Studio keeps `.studio/made.json`: a JSON object from project path to the lowercase hex sha256 of the
file's bytes as Studio last wrote them (`deleted` for a file it deleted). An edit sets the entry of each file it writes only when the file's bytes before
the edit equal its entry (with no entry: its bytes at the base), so a change made outside Studio is never taken in;
`revert-path` and `confirm` set the entry whatever it held; a successful source merge sets it, under the same condition
as an edit, for each file both sides changed. The file is committed with every saved version and is part of each
edit's journal entry (Undo and Redo restore it): the entry holds, for the files the edit wrote, their `made.json` value before and after, never the
whole file, so entries of other files stay as they are. A file whose path zone is Free that differs between the base and the head and whose value at the head (its sha256, or `deleted`) is not
its entry at the head, gives the Warned finding (path, `hand`).

### SP-3.3 Warned kinds the engine adds (not seen by the zone check)

- `warning-hidden`: hiding, on an Original screen, a part whose words read as a warning (
  `warns_at`, rw:studio/engine/src/flags.rs:107@3cae2d6f, unchanged). On Your screens it stays today's flag, no override.
  Two other edits of an Original screen can take a warning away and have the same kind: any `style` of words that are a
  warning in at least one place that shows them (whatever the new colour, size, weight or side), and a picture put in, replaced,
  moved or resized where it lies free on top of a part that holds a warning (a reason on record for that picture holds for
  its later moves, sizes and replacements). Free are: a background (it lies behind the
  words), a picture in a row or column (it has its own room), and a move.
- `bridge`: `wire` on a button of an Original screen whose press gives the wallet program work. The engine follows the
  press handler through the skin's own callbacks, functions, `<=>` aliases and every use of the component. It is work when
  it reaches a `<Name>Bridge.<member>` other than `ShellBridge.navigate`, or a callback of a window of the app, which only
  the wallet program answers. A press that only changes what the skin shows, or only navigates, is no work.
- `funds-words`: changing words of a part that shows on at least one funds screen (SP-5) when the file is not in
  `[funds] files` (a shared part such as a widget). The engine knows the screens a part shows on (today's "on how many
  screens" count).
- `warning-words`: changing words that read as a warning (today's test for the `warning-words` flag,
  rw:studio/engine/src/ops.rs:1511-1514@3cae2d6f for words in Slint, rw:studio/engine/src/ops.rs:1522@3cae2d6f and
  rw:studio/engine/src/ops.rs:1541@3cae2d6f for words in Rust), on any screen but a screen of yours. On Your screens it
  stays today's flag, no override (STOP-2, decided).

### SP-3.4 The zone of every crate, path and construct

| What | Zone | Kind |
|---|---|---|
| `crates/mr-gui-ui/ui/**` (all 40 `.slint` files, fonts, img, `studio-art/`, `yours/`) | Free | (constructs: SP-3.2) |
| `crates/mr-gui-ui/ui/app.slint` (the export list) | Warned | `bridge` |
| `crates/mr-gui-ui/build.rs`, `crates/mr-gui-ui/src/**`, `crates/mr-gui-ui/Cargo.toml` | Core | |
| The Route list in Slint (C1 in `bridge.slint`) | Warned | `route` |
| The router in Slint (C4, in `shell.slint` and every screen) | Warned | `router` |
| Bridges in Slint (C2, C3) | Warned | `bridge` |
| `crates/refugium-bridge/src/route.rs` (Route, ALL, SIDEBAR, label, needs_profile) | Warned | `route` |
| `crates/refugium-bridge/src/lib.rs`, its `Cargo.toml` | Core | |
| `crates/refugium-words/src/{shell,wizard}.rs` | Free | |
| `crates/refugium-words/src/{balance,create,dashboard,grid,restore,saveload,send,wallet,variants}.rs` | Warned | `funds-words` |
| `crates/refugium-words/src/lib.rs`, its `Cargo.toml` | Core | |
| `crates/mr-gui/src/{main,zero_free,child,protocol,diagnostics,clipboard,launcher,args,test_hooks}.rs`, `crates/mr-gui/src/kit_readback/model.rs` | Core | |
| `crates/mr-gui/src/{save_load,create_round,round_fields}.rs`, `crates/mr-gui/src/restore_round/public_scan.rs` | Warned | `secret` |
| every other file of `crates/mr-gui/src/**` (the router in Rust, `shell.rs` `to_ui`/`from_ui` rw:crates/mr-gui/src/shell.rs:376@bc15dcf5, and the other glue) | Warned | `glue` |
| `crates/mr-gui/{build.rs,Cargo.toml,tests/**,examples/**}` | Core | |
| `crates/refugium-view/**` (including what stays in the `texts.rs` files, fixtures, `variants.rs`) | Core | |
| `crates/refugium-node/**` | Core | |
| `studio-base.toml`, `Cargo.toml`, `Cargo.lock`, `third_party/**`, `fuzz/**`, `ci/**`, `scripts/**`, `.github/**`, `flake.*`, `design/**`, every other path | Core | |
| `.studio/**` (Studio's records) | not a code path: ignored by the zone check, written only by Studio | |

### SP-3.5 Where the manifest is read from

Never from the project's working tree. The engine and the zone check read `studio-base.toml` with
`git show <base>:studio-base.toml`, where `<base>` is the project's base commit: the commit at the ref
`refs/studio-base/<slug>` (new; outside `refs/studio/<slug>/`, where every saved version lives, so no version name can collide with it; `<slug>` as today's `refs/studio/<slug>/Original`,
rw:studio/engine/src/projects.rs:86@3cae2d6f). Studio sets it when it makes the project and moves it to the source repository's HEAD commit that was brought in (`head` at rw:studio/engine/src/projects.rs:75@3cae2d6f), never to the project's own HEAD after the merge, after each successful "bring the newest source in" (both the fast-forward and the merge branch of
rw:studio/engine/src/projects.rs:83-96@3cae2d6f). A project that is not a git worktree (the engine's own tests) reads
`studio-base.toml` from its root on disk; that is a folder with no `.git` at its own root, and nothing else. The source repository is read at its HEAD commit, by `open` only. The build's copy (`.build-<project>`) uses the base commit of the project it is built
from, passed in by `build`. Any other folder with neither a base ref nor `Original`, and any git command that fails here, is refused by every verb with
`This folder is not a Studio project: it has no base commit.` and exit 1. `Original` is made only when a project is made, never by `save`.
A project with no base ref (made before P0) uses the commit at `refs/studio/<slug>/Original` as its base for reading the manifest
and for `revert-path`; no `studio-base.toml` is there, so E-4 applies. The base ref is created only when a project is made, or by a
successful "bring the newest source in" (below), or on opening in the third case here.

A project added again on a branch that already exists (its folder was deleted) is not made anew: its base ref and `Original` stay as they are, and
the newest source is then brought in as for any open project. When there is nothing to bring in, it says
`Added the project “<name>” again. Its saved versions are still there.` When a project is opened and its HEAD already contains the source repository's HEAD,
the base ref is set to that source HEAD if there is no base ref or the base commit is an ancestor of it; otherwise it stays. A project is not made
when another project's branch has the same `<slug>`: `The name “<name>” is too close to the project “<other>”. Choose another name. Nothing was
made.` and exit 1; projects that exist already still open.

When the newest source has another `ui.dir`, `ui.yours_dir` or `art_dir` than the project's base (for a base with no manifest: those of
`old-base.toml`, SP-9 E-4), it goes in only by fast-forward, and only into an untouched project: no undo history, no version but `Original`, a HEAD
that is an ancestor of the source's, and no file under the folders a version holds or `.studio` that differs from HEAD, untracked files
included (ignored ones do not count). Into any other project it does not go in: no file, record or ref changes, and the message is `The project stays on the source it was made
from; newer source did not go in. It keeps the app's screens or pictures in another folder, and Studio does not move your work there. To work on the
newest source, make a new project; this one and its versions stay as they are.` Studio never moves the holder's files from one folder to another. A
project joined to such a source by plain git (its HEAD contains the source's) is judged by its files as they stand.

When the newest source does not go in for another reason, the message is
`The project stays on the source it was made from; newer source did not go in.` and, when the project has edits not saved as a version, also
`Save a version, then open the project again to try once more.`

When a file of the holder's own, which git does not track, stands where the newest source puts one, nothing is merged,
and the message is `The project stays on the source it was made from; newer source did not go in. It has a file <path>,
and you have one of your own there. Move yours to another place, then open the project again.` (`one of your own there
that git ignores` for an ignored file; when the file of the holder's is under `<path>`, `a file of your own there, <mine>,`
with ` that git ignores` after it for an ignored one). For a folder the source has renamed, `<path>` is the path the merge
would make. An ignored file with the very bytes the source brings is not in the way; when git gives the merge up, such a
file is put back.

### SP-3.6 What Warned covers (Brian asked for more than words and skin)

Exactly these, each overridable with a reason: the Route list (Rust and Slint); the router (screen conditions in Slint,
`to_ui`/`from_ui` and the other Warned code in `crates/mr-gui/src`, SP-2.4, the code that handles a password or a
passphrase under its own kind `secret`); the bridge declarations and every use of a bridge member
in Slint (adding, removing or re-pointing wallet data or a wallet call on a part); the app's export list; words on
funds screens (the 9 Warned words files, the 19 funds `.slint` files, and shared parts shown on a funds screen); hiding
a warning, changing its words or its look, or putting a picture over it on an Original screen (SP-3.3); promoting a screen of yours into the real flow (SP-6); a change made outside Studio to a Free
file of any type (kind `hand`, SP-3.2). Nothing in Core can be
overridden.

## SP-4 Studio's behaviour per zone

### SP-4.1 Free

As today: the edit is made, no question, no override. Today's flags that are not zone flags stay as they are
(`no-code`, `unwired`, `copied`, and `warning-words` on Your screens only, SP-3.3).

### SP-4.2 Warned

Before writing, the engine computes the edit's Warned findings: every (path, kind) from SP-3.1 (whole-file Warned
paths), SP-3.2 (constructs C1-C5, never `hand`, comparing the file's text before and after the edit) and SP-3.3.

**An earlier change with no reason.** When one of these (path, kind) findings, a whole-file Warned path or C1-C5, is already a finding of the
project's files before the edit (against the base, SP-8) and no record meets it, the edit is not made, with or without a reason. This does not
apply to `confirm`, which is the way out, and an edit with a Core path is refused as Core first (SP-4.4, exit 2). Stdout:

    Not made: <path> already has a change with no reason given.
    To keep that change, run: mr-studio confirm <path> --override "WHY"
    To put the file back as it is in the source, run: mr-studio revert-path <path>
    Then make this edit again.

and exit 3 (`<path>` the first such path in code-point order). The window's status line is
`Not made: <path> already has a change with no reason given. Open Review, choose Keep it or Put it back for that file, then make this edit again.`

**In the window.** A dialog: title `Are you sure?`; text `<will> It changes <phrase>. If you go on, Studio makes it
and flags it for review: under Review, in the build report and in every work order.` (one line per further kind,
`It also changes <phrase>.`). `<will>` says what the edit will do, never what was done: for new words
`This changes “<old>” to “<new>”.` (both in full, with the place or places after them when the label names them), for a
button `This makes the button “<name>” open <screen>.`, otherwise the label turned into `This <does> <rest>.` (`Hid “Send”`
reads `This hides “Send”.`). The text scrolls inside the dialog when it is long, and the two buttons stay on the window. Then a box headed `Why?`; buttons `Make it anyway` (grey until the box holds a reason, with
the hint `Say why first.`) and `Cancel`. The window sends back the findings the dialog showed; when the edit's findings, or the dialog's sentence, are not the same any more, nothing is written and the
dialog opens again with the new text and an empty `Why?`. A reason over 500 characters: the button is grey with the hint
`A reason is at most 500 characters.` and the text stays. `<label>` is the edit's own label (the text today's `Change::new` gets, e.g.
`Made Continue open Backup check`); the new verbs' labels are `Kept the changes to <path>` (`confirm`), `Put <path>
back as it was` (`revert-path`) and `Put the screen “<name>” in the app's own screens` (`promote-screen`, `<name>` the
screen's title). Two labels read otherwise. A label that does not start with one of those verbs keeps the form
`“<label>” changes <phrase>.` (or `<label> changes <phrase>.` when it holds a quotation mark `“`). The core refusal of SP-4.4 does not quote a label that holds one:
`Not made: <label>. This would change the wallet's core (<path>). Studio never changes the core.`. The dialog of `Keep it`
(label `Kept the changes to <path>`) asks about what is in the file already: `<path> has a change to <phrase>. If you go
on, Studio keeps it and flags it for review: under Review, in the build report and in every work order.`, one line
`It also has a change to <phrase>.` per further kind; for kind `hand` both are `<path> has a change made outside Studio,
which Studio cannot check part by part.` and `It also has a change made outside Studio, which Studio cannot check part
by part.`
Phrases by kind:

| kind | `<phrase>` |
|---|---|
| `route` | `the list of the app's screens` |
| `router` | `which screen the app shows when` |
| `bridge` | `what the screens and the wallet program pass to each other` |
| `glue` | `the wallet program's own code` |
| `secret` | `the wallet program's code that handles passwords and passphrases` |
| `funds-words` | `words on a funds screen` |
| `warning-hidden` | `a warning the wallet shows` |
| `warning-words` | `the words of a warning the wallet shows` |
| `hand` | `a change made outside Studio, which Studio cannot check part by part` |

**On the command line.** Every verb that edits (`hide`, `show`, `text`, `placeholder`, `style`, `move`, `art-in`,
`art-replace`, `background`, `art-out`, `art-set`, `wire`, `new-screen`, `copy-screen`, `rename-screen`,
`delete-screen`, `add`, `delete`, and the new `promote-screen` and `confirm`) takes `--override "WHY"`. This section
does not apply to `revert-path`, which needs no reason: it only puts a file back as it is at the base commit.
Without it a Warned edit is not made; stdout:

    Not made: “<label>” changes <phrase>.
    To make it anyway, run it again with --override "WHY" (the reason is kept and shown for review).

and exit 3; for an edit with several kinds, one line `It also changes <phrase>.` per further kind follows the
`Not made:` line. With `--override`, the edit is made, and after today's output one line per finding:
`  OVERRIDE: <phrase> (<path>): <reason>`. `--json` adds `"overrides": [{"path": ..., "kind": ..., "reason": ...}]`
to the outcome. Order: kinds (the `Not made:` line, the `It also changes` lines, the dialog's lines) once each, in the
order of the phrase table; findings (the `OVERRIDE:` lines, the records and their ids, the `--json` list) by path in
code-point order, then kind in the table's order.

`confirm` without a reason keeps nothing; the change is in the file already, so it says, with exit 3:

    Not made: <path> has a change to <phrase>.
    Keeping it needs a reason. Run it again with --override "WHY" (the reason is kept and shown for review).

with one line `It also has a change to <phrase>.` per further kind after the first line (for kind `hand` both read as in the dialog of
`Keep it`, above).

**The reason.** Trimmed, every whitespace run folded to one space. Before that, control characters other than whitespace and
characters nobody sees (Unicode's Default_Ignorable_Code_Point) are taken out. With no letter and no digit left it is empty. A reason that starts with `--` (the next option,
taken as the reason by mistake) counts as empty. Empty: not made, stdout
`Not made: an override needs a reason. Say why after --override.`, exit 3 (the window cannot send one: the button is
grey). Longer than 500 characters: not made, stdout `Not made: a reason is at most 500 characters.`, exit 3. A
`--override` on an edit with no Warned finding is ignored (no record, no message).

**The record.** `.studio/overrides.json` (committed with every saved version, as `flags.json` is,
rw:studio/engine/src/ops.rs:44-56@3cae2d6f): a JSON array; one object per finding, fields in this order:
`id` (`o-1`, `o-2`, ... never reused in a project), `path`, `kind`, `address` (the part's address, or `""`), `edit`
(the label), `reason`, `via` (`window` or `cli`), `at` (UTC, `YYYY-MM-DDTHH:MM:SSZ`), `after` (the content the reason approves: the
lowercase hex value the zone check compares, SP-8; `""` for the kinds of SP-3.3, which only the engine computes). Findings of one edit share
`edit`, `reason`, `via` and `at`. The records are part of the edit's journal entry: Undo removes them, Redo puts them
back. On an Original screen a `warning-hidden` or `warning-words` finding writes its record and no flag; every other flag (`button` among them) is
written as today, beside a record or not. `show` of a hidden warning takes the `warning-hidden` record of its hide (not of a new look) away in the same journal entry.
`address` follows the part through later edits as a flag's does; it is `""` for `confirm` and `promote-screen` and once the part is deleted.

**A record file that cannot be read.** When `.studio/overrides.json` or `.studio/made.json` exists and does not read as its form, every verb that writes
the project except `load`, plus `overrides`, `save` and the exports, and the window's edits, refuse with `.studio/<file> is not readable. Nothing was
changed. Correct the file, or load a saved version (mr-studio load "<NAME>").` and exit 1. Studio never writes over such a file, except `load`. A
missing file is empty.

### SP-4.3 Where every override shows

- **Review** (window): a group `Overrides`, one row per record:
  `<edit> — <phrase>: <reason>`, with `<path>` under it in small print; clicking a row with an address selects the
  part. A group `Needs a decision` with the lines of SP-9 (E-1, E-8 and the lines after them): each Warned row has the buttons `Keep it` (the Warned
  dialog, then `confirm`) and `Put it back` (`revert-path`); a Core row has `Put it back` only, and there it asks
  first, since Undo cannot bring the change back (SP-4.4): title `Put it back?`, text `<path> goes back to what the wallet's core has. Your change to
  it is lost, and Undo can't bring it back.`, buttons `Put it back` and `Cancel`. `Needs a decision` stands first in Review, before the flags, because
  it stops a build; `Overrides` and `Core work orders` stand after the flags in that order. An empty group says `Nothing needs a decision.`,
  `There are no overrides.`, `There are no core work orders.` When the zone check could not run (SP-8), `Needs a decision` has the one row
  `The zone check could not run (<reason>), so Studio cannot say what needs a decision.`, never `Nothing needs a decision.`
  A file of which only the permissions changed cannot be kept; its line, in place of any other, is
  `Only the permissions of <path> changed, and that cannot be kept. To put them back, run: mr-studio revert-path <path>`
  and it has `Put it back` only. A link or a repository of its own, in any zone, has neither button; its line, one in
  place of any other, is the one a refused build writes (SP-9): `<path> is a link or a repository of its own, and Studio
  cannot keep it. Take it away, and put a plain file there if you need one.`
- **Build report** (`report.md`, written by rw:studio/engine/src/build.rs:124@3cae2d6f): after the Flags section,
  `## Overrides: Warned edits made anyway, with the reason given`, one line per record
  `- <edit> — <phrase> (<path>): <reason> [<via>, <at>]`, or `None.`; then `## Zone check` with the zone check's last
  line (SP-8).
- **Work order and to-do list** (`work-order.md`, `todo.md`, rw:studio/engine/src/export.rs:709@3cae2d6f and
  rw:studio/engine/src/export.rs:1181@3cae2d6f): a section `## Overrides in this build`, the same lines as the build
  report, for every record of the project as its files are now; `None.` when there are none.

### SP-4.4 Core

An edit with any Core path is not made (none of it, also where its other places are Free), except `revert-path`:
it only puts a file back as it is at the base commit, so it may touch a Core path, and there it cannot be undone.
A new file in the core that it removes keeps the message `Put <path> back as it was.`, because Undo does not bring back a revert in the core.
Undo and Redo refuse a step that would write a Core path (zones at the project's base now), with
`<path> is in the wallet's core, so “<label>” can't be undone. Nothing was changed.` (`redone` for Redo) and exit 1;
the history is unchanged, so Undo stops at that step.
`load` never writes a Core path. It loads the version with the project's base merged in: the files of `git merge-tree --write-tree <base> <version
commit>`, which moves no ref and writes no file; when the base is an ancestor of the version commit that is the version itself. So a version saved
before the newest source came in is loaded into the newest source, and stays as it was saved. A Core file
stays as the project has it; when the version holds there other bytes than the merge's base side, the output ends with
`  Note: version “<NAME>” holds a change to the wallet's core (<path>); that file was left as it was.` (`<path>` the first such path in code-point
order, followed by ` and <n> more` when there are more), and the exit is 0. When the merge has a conflict, nothing is written: `Version “<NAME>” and
the newest wallet source changed the same lines of <path>, so it cannot be loaded here. Nothing was changed; the version stays as it was saved.`
and exit 1 (`<path>` the first conflict in code-point order). `load` puts `.studio/made.json` and `.studio/overrides.json` back as the version holds
them; then, only for a file whose merged bytes differ from the version's own, it sets the `made.json` entry as a source merge does (SP-3.2). It is
one undoable edit, as today.
A version that differs from the project only in Core files (or in a link or a repository of its own) loads: the output is
`Loaded version “<NAME>”.` with the `Note:` lines, and there is nothing to undo. For each link or repository of its own
in the version the output also has `  Note: version “<NAME>” has a link or a repository of its own at <path>, which Studio
does not load; what you have there was left as it was.` A file git does not track that a load writes over or removes is
named: an ignored one by `  Note: <path> is a file of yours that git ignores; the load wrote over it. Undo brings it back.`
(or `removed it`), any other by `This also took away the hand change in <path>. Undo brings it back.`

A write through a link is refused with `Nothing was changed: <at> is a link to another place, and Studio does not write
through it. Put the folder itself there, then try again.` (`<at>` the first link on the way), or `Put a plain file there`
in place of `Put the folder itself there` when `<at>` is the file itself.

Stdout, and the window's status line:

    Not made: “<label>” would change the wallet's core (<path>). Studio never changes the core.
    A core work order for the wallet team is in <order path>.

`<path>` is the edit's first Core place (by path, then line), followed by ` and <n> more` when it has more; one edit
writes one order. Exit 2. The core work order is `<project>/studio-exports/core/<YYYY-MM-DD>-<NNN>/core-order.md`
(local date; `NNN` the next free three-digit number over all folders of `studio-exports/core`, from `001`: one more than the highest `<NNN>` of a folder there named
`<YYYY-MM-DD>-<NNN>`, so a number is never used twice, also after a folder is deleted; other folders are ignored; after
`999` comes `1000`). Its text:

    # Core work order <NNN>

    Project: <project name>
    Source: commit <base commit>
    Asked in Studio: <label>
    In the core: <path>:<line> (<crate>)
    What would change: <before> → <after>
    Why Studio did not make it: the places above are in the wallet's core. Studio never changes the core.

    For the wallet team: decide whether to make this change, and make it in the wallet repository through its own review.

The `In the core:` line is repeated for each Core place, by path, then line. `<crate>` is the name of the workspace crate
whose directory holds the path, or `workspace` when none does. For a words edit `<before>`/`<after>`
are the old and new words in quotes and one more line follows the last:
`These words live in a core file. If the wallet shows them as words, moving them to crates/refugium-words lets Studio change them next time.`
(SP-2.7). For any other edit `What would change: see the edit` (no before/after). Review gets a group
`Core work orders`, one row per order, by number: `<NNN> <label>` with `<order path>` under it in small print.

### SP-4.5 Command line and exit codes

**Printed commands.** Wherever this spec prints a command that starts `mr-studio`, the program prints in its place the words that run it for this
project: with `STUDIO_CLI` set (`scripts/studio.sh` sets it, for the window too, to `STUDIO_PROJECTS='<projects folder>'
'<checkout>/scripts/studio.sh' cli`, on one line, so that it reaches the project from any terminal) `$STUDIO_CLI --project '<project name>'`, else
`'<folder of the running program>/mr-studio' --project '<project folder>'`; a bare `mr-studio` is on nobody's PATH. A placeholder in double quotes
that the program has a value for (`"<NAME>"`) loses them and the value is quoted by the next sentence; one it has no value for (`"WHY"`, and
`"<NAME>"` in the message for an unreadable record file) is printed as it is, quotes and all. A single quote in a value is written `'\''`; a path, a version
name or a screen with any character outside `A-Za-z0-9_./-` is put in single quotes the same way.

Exit codes of `mr-studio` (today 0 and 1, rw:studio/engine/src/main.rs:558-566@3cae2d6f): `0` done; `1` any other
error (meaning unchanged); `2` refused because it would change the core (an order was written) or a build refused by
a Core finding; `3` a Warned edit not made (no or bad reason) or a build refused by a Warned finding. New verbs:

- `zone PATH...`: one line per path, `<path>: free`, `<path>: warned (<kind>)` or `<path>: core`, and `<path>: not code` for a path under `.studio/`
  (Studio's records, SP-3.4); exit 0. When `mr-studio zone` refuses a path (SP-3.1), it prints that refusal line
  alone, nothing for the other paths, and exits 1.
- `overrides [--json]`: the records, one line each as in Review; exit 0. In file order; with no record it prints
  `None.` (with `--json`, `[]`).
- `confirm PATH --override "WHY"`: for a change already made (SP-9 E-1, E-8), records one override per Warned finding of
  that path that no record meets, each with `after` its value in the project's files (for `hand` it also sets the
  file's `made.json` entry, SP-3.2); refused with `Nothing to confirm: <path> needs no override.` and exit 1 when the zone check
  finds no Warned finding there without a record; when the zone check could not run (SP-8), refused with
  `Not confirmed: the zone check could not run (<reason>).` and exit 1; on a Core path, refused with
  `<path> is in the wallet's core and cannot be kept. To put it back, run: mr-studio revert-path <path>` and exit 1.
- `revert-path PATH`: puts the file back as it is at the base commit, as one undoable edit (not on a Core path,
  SP-4.4); a file that is not in the base commit is deleted (its `made.json` entry becomes `deleted`). The compile check
  never takes it back: when it fails, the output ends with `  Note: the project does not compile now. Put back the other files changed with it, or
  run mr-studio check.` and the exit is 0. Refused with
  `<path> is as it was.` and exit 1 when unchanged; with `Studio's own records cannot be put back this way.` for
  `.studio/**`, exit 1; with `<path> is not a file of this project.` and exit 1 for a folder, a path outside the
  project, or a path that is neither in the project's files nor in the base commit.
  For a file that is not in the base commit and not in the core the message is
  `The original has no <path>, so it was removed. Undo brings it back.` Where only the file's mode differs, the mode is
  put back: `Put the file mode of <path> back as it was.`, and `confirm` of such a file is refused with
  `Only the file mode of <path> changed, and that cannot be kept. To put it back, run: mr-studio revert-path <path>`.
- `promote-screen SCREEN --override "WHY"`: SP-6. Refused before the Warned question, with exit 1 also without
  `--override`: `There is no screen “<SCREEN>”.` when no screen has that id (today's text,
  rw:studio/engine/src/yours.rs:130@3cae2d6f), and `“<name>” is in the app's own screens already.` for an Original
  screen or a screen of yours promoted before (`<name>` the screen's title).

Help (`mr-studio --help`, today's text at rw:studio/engine/src/main.rs:14-66@3cae2d6f) gains these lines. Each block
below is indented four spaces more than the help; descriptions start in column 36, as today's. After the `art [GROUP]`
line:

      zone PATH...                     the zone of each path: free, warned (and why), core,
                                       or not code
      overrides                        the edits made anyway, each with the reason given

After the `wire ADDRESS SCREEN` line:

      confirm PATH --override WHY      keep a change Studio did not make part by part, or one
                                       the newer source now asks a reason for
      revert-path PATH                 put a file back as it is in the source

After the `rename-screen SCREEN NAME | delete-screen SCREEN` line:

      promote-screen SCREEN --override WHY
                                       put a screen of yours in the app's own screens

Before the `An address looks like` line, followed by one empty line:

    Some edits change more than words and looks (the list of screens, the wallet program's own
    code, words on a funds screen). Studio makes them only with --override "WHY"; the reason is
    kept and shown for review. Studio never changes the wallet's core: it writes a core work order
    for the wallet team instead.
    Exit codes: 0 done, 1 any other error, 2 it would change the core, 3 it needs a reason
    (--override "WHY"; for a build, confirm PATH --override "WHY").

## SP-5 Funds screens: the word list goes

`funds()` (rw:studio/engine/src/export.rs:238@3cae2d6f, word list `FUNDS_WORDS` at
rw:studio/engine/src/export.rs:37@3cae2d6f, called at rw:studio/engine/src/export.rs:371@3cae2d6f,
rw:studio/engine/src/export.rs:372@3cae2d6f and rw:studio/engine/src/export.rs:1265@3cae2d6f) is deleted. A screen is
a funds screen if and only if its id is in `[funds] screens` of the manifest; a screen of yours is never one; a copy
is one if its source screen is one (today's rule at :370-372); when the source's id is not in the screen list, the copy is one unless that id is in
`[funds] not_screens`. The text `FUNDS` (export.rs:28) is unchanged.
`screens --json` gains a field `funds` (bool). The manifest check (SP-8 `manifest`) cannot see screens; the engine
refuses to open a project whose screen list holds an Original screen in neither `[funds] screens` nor
`[funds] not_screens` with `The base does not say whether screen <id> is a funds screen. (studio-base.toml, [funds])`,
exit 1, so a new wallet screen is classified by the wallet team before Studio edits anything. The list tested is that of the project's base commit. An
Original screen that only the project's files hold counts as a funds screen and does not stop Studio.

The 66 screens Studio lists on bc15dcf5 (engine `screens`, run): 37 funds, 29 not.

**Funds (37):** round-send, round-send/save-dialog, round-refresh, round-refresh/save-dialog, round-move-forward,
round-move-in, wallet, dashboard, node, dialog/receive-picker, dialog/sitting-guide, dialog/save-dialog, dialog/open-dialog, create-setup,
create-setup/step-1, create-setup/step-2, create-setup/own-step-2, create-setup/step-3, create-setup/own-step-3,
create-setup/step-4, create-setup/own-step-4, create-setup/step-5, create-setup/own-step-5,
create-setup/own-step-5-b, create-setup/own-step-6, create-setup/own-step-6-b, create-setup/own-step-6-c,
create-setup/overview-page, create-setup/save-dialog, restore, restore/public-kit-viewer, restore/step-1,
restore/step-2, restore/step-3, restore/step-4, restore/step-5, restore/step-6.

**Not funds (29):** start, overview, receive, epochs, setups, plates-kits, signers, recovery-manual, create-wizard,
open-from-plates, report-compromise, rail-plates, rail-signers, rail-settings, tour, finding-your-way, manual-page,
glossary-page, dialog/close-question, dialog/item-list, dialog/delete-question,
dialog/mint-question, dialog/reopen-question, dialog/add-dialog, dialog/refuge-delete, dialog/open-question-saved,
dialog/open-question-unsaved, dialog/explainer-modal, dialog/off-modal.

This is the recon's evidence set (bridges carrying amounts, addresses, fees, seeds or keys, passwords or node state),
with the whole Create (16 ids) and Restore (8 ids) groups funds as the recon advised. `dialog/sitting-guide` is funds
(STOP-4, decided): it takes today's block height for the plan and approves the start of the sitting
(rw:crates/mr-gui/ui/round/create.slint:4289-4300@bc15dcf5, rw:crates/mr-gui/ui/round/create.slint:4364-4375@bc15dcf5),
and lists the plan's seeds, keys and plates. Against the word list:

**Missed by the word list, funds after (14):** dashboard, node, dialog/save-dialog, dialog/open-dialog,
create-setup/save-dialog, create-setup, create-setup/step-1, create-setup/step-2, create-setup/own-step-2,
create-setup/own-step-3, create-setup/own-step-6, create-setup/own-step-6-b, create-setup/own-step-6-c,
create-setup/overview-page.

**Flagged by the word list, not funds after (7):** receive, signers, open-from-plates, plates-kits, rail-plates,
rail-signers, dialog/mint-question.

(A rule from bridge reach alone was measured and rejected: a screen whose tree names one of the funds bridges flags 54
of 66, because the shared page element `shell.slint#AppWindow/0.9` and the footer reach NodeBridge and SaveLoadBridge.)

**The 17 funds files** (`[funds] files`, for C5; relative to `ui.dir`): every file whose components show only on funds
screens (measured: dashboard/{edge-bar, epoch-register, grid, lock-symbol, presentations, refuge-label, station-map,
wallet-entry}, round/{action, balance, node, receive_picker, send}, wallet.slint) plus round/create.slint,
round/restore.slint and round/save_dialog.slint (they hold CreateScreen, RestoreScreen and the save and open dialogs;
their other uses come through the shared page element above).

The lists above describe bc15dcf5. The current manifest also treats the Kits page and both save dialogs as funds
screens. Their files belong to the funds files for the same reason as the other save dialogs.

- Additional funds screens (40 funds screens) — `rail-kits`, `dialog/kits-save-dialog`, `dialog/policy-save-dialog`
- Additional funds files (19 funds files) — `round/kits.slint`, `round/policy.slint`

## SP-6 Your screens: the skin-side registry

**Shipped in the wallet (P0, holder-invisible).** `crates/mr-gui-ui/ui/yours/nav.slint`, Free, holds the global `YourScreens` below, so that a screen of
yours can import it without importing the host; `crates/mr-gui-ui/ui/yours/host.slint`, Free, imports it, exports it again
(`export { YourScreens } from "nav.slint";`) and holds the component:

- `export global YourScreens` with `in-out property <string> current: "";`, eight back slots
  `in-out property <string> back-1: "";` to `back-8`, and three public functions: `open(id: string)` (shifts the slots
  down one, puts `current` in `back-1`, sets `current = id`), `back()` (sets `current = back-1`, shifts the slots up one,
  `back-8 = ""`; an empty `back-1` therefore shows the original route again), `leave(to: Route)` (clears `current` and
  every slot, then `ShellBridge.navigate(to)`).
- `export component YourScreensHost inherits Rectangle`, filling the window with `background: Theme.ground;`, holding a
  `FocusScope` that takes the focus when shown and calls `YourScreens.back()` on Esc, and between the two comment lines
  `// studio-registry-begin` and `// studio-registry-end` no branch.

`shell.slint` (rw:crates/mr-gui/ui/shell.slint:1-25@bc15dcf5 imports) gains, as its last import,
`import { YourScreens, YourScreensHost } from "yours/host.slint";` and, as the last child of `AppWindow` (after the
Receive picker, rw:crates/mr-gui/ui/shell.slint:719@bc15dcf5, so no existing element address moves),
`if YourScreens.current != "": YourScreensHost { }`. With `current` always empty the wallet shows nothing new. `app.slint` (Warned, `bridge`, SP-3.4) gains one line after the `HelpBridge` export,
`export { YourScreens } from "yours/host.slint";`, so the Rust side gets a `YourScreens` global (Slint makes a Rust API only for exported globals); `YourScreensHost` is not exported.

**What Studio writes for a screen of yours (Free).** Its file `ui/yours/<name>.slint` (today's naming,
rw:studio/engine/src/yours.rs:22@3cae2d6f), which takes `YourScreens` from `nav.slint`; one import at the top of `host.slint`; and one line
`if YourScreens.current == "<id>": <Comp> { }` inside the registry markers of `host.slint`. `<id>` is today's route name (`your-backup-check`). Wiring a button to it writes
`YourScreens.open("<id>")`; its Back button `YourScreens.back()`; one of its buttons wired to an original screen
`YourScreens.leave(Route.<name>)`. No Route variant, no `route.rs`, `shell.rs` or `bridge.slint` edit (today's writes at
rw:studio/engine/src/yours.rs:792@3cae2d6f, :866 and :980 go). Rename and delete edit only `ui/yours/**` and the button
lines that name the id. Its title is in the first line of its file, `// Your screen “<title>”, made in Studio`; without that line the title is the id's words without `your-`.
Rename writes that line again; promote also writes the title to `Route::label`. The engine lists each registry line of `host.slint` as a screen of yours (`screens`: id
and route `<id>`, kind `main`, `yours` true, the address of its component); shots and the window show it by setting
`YourScreens.current` to `"<id>"`. In `studio/app`, `go` to an id that has a registry line sets
`YourScreens.current` to it; `go` to any other id first clears `current` and the eight back slots, and an id that is neither a route nor in the
registry changes nothing and answers `There is no screen “<id>”.` The route the app reports, in its answers and in the `route` event it sends when the
screen changes, is `YourScreens.current` when that is not empty, else the route as today; the event is also sent when only `current` changed. `reach` reports each button holding `YourScreens.open("<id>")` as a way in.

**Promote (Warned).** `promote-screen SCREEN --override "WHY"` (window: *This screen*, button `Put it in the app's
own screens`, with the Warned dialog) does today's registration: a Route variant in `crates/refugium-bridge/src/route.rs`
(ALL, label, `needs_profile` list), both conversions in `crates/mr-gui/src/shell.rs`, the Slint enum in `bridge.slint`,
a branch in `shell.slint`; removes its line from the registry; rewrites `YourScreens.open("<id>")` to
`YourRoutes.open(Route.<id>)` everywhere, and in the promoted screen's own file `YourScreens.back()` to `YourRoutes.back()`. `YourRoutes.open` and
`YourRoutes.back` go to their route with `YourScreens.leave(to)`, so the host closes. `YourRoutes` is today's Route-typed way back
(rw:studio/engine/src/yours.rs:644@3cae2d6f), renamed from `YourScreens` and kept in `ui/yours/back.slint` only
while a promoted screen exists. Overrides recorded: `route.rs` (route), `shell.rs` (glue), `bridge.slint` (route),
`shell.slint` (router) and (bridge), and, on the first promote, `ui/yours/back.slint` (router) and (bridge): one
record per finding, one reason. A promoted screen is not demoted (delete it instead).
Rename and delete of a promoted screen edit those same places and are Warned the same way: one record per finding, one reason. `back.slint` goes with
the last promoted screen.

**The test that pins Route.** test:crates/mr-gui/tests/round_screens.rs::route_all_is_the_ui_route_enum@bc15dcf5
(rw:crates/mr-gui/tests/round_screens.rs:7204-7206@bc15dcf5) stays and keeps its meaning; only its path changes (SP-11).
Default screens of yours never touch Route, and a promotion edits both enums and `ALL` together, so it passes in both.

## SP-7 `studio-base.toml` v0

At the wallet repository root, Core. Every key is required; an unknown key or a `contract` other than `1` makes the
engine refuse the project with `studio-base.toml: <reason>.` and exit 1. Paths are repository-relative unless noted.

The reasons, one text per refusal. `<key>` is the dotted TOML key; an entry of `[[zone]]` is written `zone[<n>]`, `<n>`
its number from 1 (e.g. `zone[12].kind`); a part that is not a bare key (`A-Za-z0-9_-`) is written as a TOML basic string
(e.g. `crates."crates/refugium-view"`). `kind` is required on a `warned` entry and absent on the others. The keys of
`[crates]` and `[deps]` are directories and crate names: the `manifest` stage checks them (SP-3.1), this list does not.
The engine prints one line: the first row below that applies, and in that row the first key in file order (a missing
key: in SP-7.1 order).

| refusal | `<reason>` |
|---|---|
| the file is not TOML | `it does not read as TOML (<the first line of the parser's message>)` |
| `contract` is not `1` | `contract is <value>, and this Studio reads contract 1 only` |
| a key is missing | `<key> is missing` |
| a key is unknown | `<key> is not a key of contract 1` |
| a value of the wrong type; a zone (a `[[zone]]` `zone`, a `[crates]` value) other than `free`, `warned` or `core`; a `kind` that is not a kind of SP-4.2's table, or on an entry that is not `warned` | `<key> has a value this Studio cannot use` |

The zone check's `manifest` stage (SP-8) reports every one of these refusals that applies, each as a `MANIFEST <reason>`
line.

### SP-7.1 Fields

    contract = 1
    [base]       id = "refugium"; name = "Refugium Wallet"
    [ui]         dir = "crates/mr-gui-ui/ui"; entry = "app.slint"; art_dir = "crates/mr-gui-ui/ui/studio-art";
                 yours_dir = "yours"; yours_host = "yours/host.slint"; route_enum = "bridge.slint";
                 router = "shell.slint"                      (the last four relative to ui.dir)
    [words]      dirs = ["crates/refugium-words/src", "crates/refugium-bridge/src", "crates/mr-gui/src", "crates/refugium-view/src"];
                 prefer = "crates/mr-gui/src"; skip_reach = ["test_hooks.rs", "screenshot.rs", "tests.rs"]
    [screens]    route_file = "crates/refugium-bridge/src/route.rs"; router_file = "crates/mr-gui/src/shell.rs";
                 name_files = ["crates/refugium-view/src/variants.rs", "crates/refugium-words/src/variants.rs",
                   "crates/refugium-bridge/src/route.rs", "crates/mr-gui/src/shell.rs",
                   "crates/refugium-words/src/create.rs", "crates/refugium-view/src/create/texts.rs",
                   "crates/refugium-view/src/create/menu/mod.rs", "crates/refugium-words/src/restore.rs",
                   "crates/refugium-view/src/restore/texts.rs"]
    [commands]   check = ["cargo", "check", "-q", "--locked", "-p", "mr-gui", "--lib"];
                 build = ["cargo", "build", "--release", "--locked", "-p", "mr-gui", "--bin", "mr-gui"];
                 binary = "mr-gui"
    [funds]      bridges = ["ActionBridge", "BalanceBridge", "CreateBridge", "DashboardBridge", "GridBridge",
                   "KitsBridge", "NodeBridge", "RestoreBridge", "RoundBridge", "SaveLoadBridge", "SendBridge"];
                 guard_callbacks = ["guard", "guard-public", "guard-secret"];
                 screens = [the 40 funds ids of SP-5 including both new save dialogs]; not_screens = [the 29 ids of SP-5];
                 files = [the 19 funds files of SP-5 including Kits and Policy, relative to ui.dir]
    [check]      zone_script = "scripts/studio-zone-check.sh"
    [crates]     "crates/mr-gui-ui" = "free"; "crates/refugium-words" = "free"; "crates/refugium-bridge" = "warned";
                 "crates/mr-gui" = "warned"; "crates/refugium-view" = "core"; "crates/refugium-node" = "core"
    [deps]       "mr-gui-ui" = ["slint"]; "refugium-words" = []; "refugium-bridge" = ["refugium-words"]
    [[zone]]     the entries below, in this order (glob, zone, kind):

| # | glob | zone | kind |
|---|---|---|---|
| 1 | `crates/*/Cargo.toml` | core | |
| 2 | `crates/*/build.rs` | core | |
| 3 | `crates/*/tests/**` | core | |
| 4 | `crates/*/examples/**` | core | |
| 5 | `crates/mr-gui-ui/src/**` | core | |
| 6 | `crates/refugium-words/src/lib.rs` | core | |
| 7 | `crates/refugium-bridge/src/lib.rs` | core | |
| 8 | `crates/mr-gui-ui/ui/app.slint` | warned | bridge |
| 9 | `crates/refugium-words/src/shell.rs` | free | |
| 10 | `crates/refugium-words/src/wizard.rs` | free | |
| 11 | `crates/refugium-words/src/**` | warned | funds-words |
| 12 | `crates/refugium-bridge/src/route.rs` | warned | route |
| 13 | `crates/mr-gui/src/main.rs` | core | |
| 14 | `crates/mr-gui/src/zero_free.rs` | core | |
| 15 | `crates/mr-gui/src/child.rs` | core | |
| 16 | `crates/mr-gui/src/protocol.rs` | core | |
| 17 | `crates/mr-gui/src/diagnostics.rs` | core | |
| 18 | `crates/mr-gui/src/clipboard.rs` | core | |
| 19 | `crates/mr-gui/src/launcher.rs` | core | |
| 20 | `crates/mr-gui/src/args.rs` | core | |
| 21 | `crates/mr-gui/src/test_hooks.rs` | core | |
| 22 | `crates/mr-gui/src/kit_readback/model.rs` | core | |
| 23 | `crates/mr-gui/src/save_load.rs` | warned | secret |
| 24 | `crates/mr-gui/src/create_round.rs` | warned | secret |
| 25 | `crates/mr-gui/src/round_fields.rs` | warned | secret |
| 26 | `crates/mr-gui/src/restore_round/public_scan.rs` | warned | secret |
| 27 | `crates/mr-gui/src/**` | warned | glue |

`funds.bridges` is used by the engine's disconnection check of copies (today's `GUARDS`,
rw:studio/engine/src/copy.rs:53@3cae2d6f, becomes `guard_callbacks`); no verb prints it (`screens --json` stays an array of screens), and it does not
decide funds screens (SP-5).

### SP-7.2 Engine coupling points replaced

| Coupling point at 3cae2d6f | Replaced by |
|---|---|
| rw:studio/engine/src/project.rs:30@3cae2d6f `UI`; :49 the `app.slint` check in `open()` | `ui.dir`, `ui.entry` |
| rw:studio/engine/src/project.rs:32@3cae2d6f `ART` | `ui.art_dir` |
| rw:studio/engine/src/rust_text.rs:14@3cae2d6f `RUST_DIRS` | `words.dirs` |
| rw:studio/engine/src/reach.rs:273@3cae2d6f, :280 (walks `RUST_DIRS`, skips three files) | `words.dirs`, `words.skip_reach` |
| rw:studio/engine/src/ops.rs:1206@3cae2d6f (prefers `mr-gui` paths) | `words.prefer` |
| rw:studio/engine/src/screens.rs:154-159@3cae2d6f (`names()` files) | `screens.name_files` |
| rw:studio/engine/src/screens.rs:459@3cae2d6f, rw:studio/engine/src/ops.rs:2826@3cae2d6f, rw:studio/engine/src/yours.rs:43@3cae2d6f (`route.rs`) | `screens.route_file` |
| rw:studio/engine/src/yours.rs:44@3cae2d6f (`shell.rs`) | `screens.router_file` |
| `bridge.slint` and the shell branch in `make_screen` (rw:studio/engine/src/yours.rs:792-830@3cae2d6f) | `ui.route_enum`, `ui.router` (promote only); `ui.yours_host` (default) |
| rw:studio/engine/src/yours.rs:22@3cae2d6f `FOLDER` | `ui.yours_dir` |
| rw:studio/engine/src/main.rs:535@3cae2d6f (`cargo check -p mr-gui --lib`) | `commands.check` |
| rw:studio/engine/src/build.rs:52-61@3cae2d6f (`cargo build ... -p mr-gui --bin mr-gui`) | `commands.build` |
| rw:studio/engine/src/build.rs:94-97@3cae2d6f, :193, rw:studio/engine/src/export.rs:137@3cae2d6f (`mr-gui` binary name) | `commands.binary` |
| rw:studio/engine/src/export.rs:37@3cae2d6f `FUNDS_WORDS` and `funds()` at :238 | `funds.screens`, `funds.not_screens` |
| rw:studio/engine/src/copy.rs:53@3cae2d6f `GUARDS` | `funds.guard_callbacks` |
| rw:studio/engine/src/ops.rs:2722@3cae2d6f, :2732, rw:studio/engine/src/yours.rs:746@3cae2d6f, :907, :1049 (`bridge.slint` imports and lookups) | `ui.route_enum`; the generated import at rw:studio/engine/src/yours.rs:671@3cae2d6f: the relative path from `ui.yours_dir` to `ui.route_enum` |
| rw:studio/engine/src/screens.rs:235@3cae2d6f (`shell.slint`) | `ui.router` |
| rw:studio/window/src/work.rs:66-68@3cae2d6f (the three directories the window watches) | `ui.dir` and every directory of `words.dirs`; one that cannot be read is an error the window shows, never an empty mark |
| rw:studio/window/src/main.rs:421@3cae2d6f (`shell.slint#AppWindow`), :778 (`mr-gui`), :1052 (the skin folder) | `ui.router`; `commands.binary`; `ui.dir`, `ui.yours_dir` |
| rw:studio/engine/src/yours.rs:283@3cae2d6f, :333, :1119, :1123 (texts naming `route.rs`, `shell.rs`) | the last path component of `screens.route_file`, `screens.router_file` (the same text at v0) |

### SP-7.3 Coupling points v0 leaves where they are (decided; each moves at P3, the repo split)

`ops.rs:2775` (the words "one open Refugium"), `yours.rs:1317` ("The Refugium shield" piece), `flags.rs` warning
words (English, not wallet-specific), `build.rs` home isolation (`OWN`, generic), `studio/app` path dependencies on
mr-gui, mr-gui-ui, refugium-view, refugium-node (rw:studio/app/Cargo.toml:14-17@3cae2d6f) and its sample data,
`studio/window/ui/pieces.slint:4-8` (build-time imports of the skin, now from `../../../crates/mr-gui-ui/ui/`), and
the `[patch.crates-io]` copy (rw:studio/Cargo.toml:35-37@3cae2d6f), and rw:studio/engine/src/ops.rs:1119@3cae2d6f, :1211
(the display trims a leading `crates/`, a Cargo layout word, not a wallet name). The engine crate still names no
wallet crate.

## SP-8 The zone check: `scripts/studio-zone-check.sh`

In the wallet repository (Core; the engine runs the copy at the base commit, `git show <base>:<zone_script>`, never
the project's own). Python 3 inside bash, like the repository's other gates; standard library only.

Usage, exit codes (`0` pass, `1` problems found, `2` bad usage or an unknown stage, `3` cannot run: a commit, the
manifest or `git` missing; on exit 2 or 3 the last line of stderr says why):

    scripts/studio-zone-check.sh check --base REV --head REV
    scripts/studio-zone-check.sh manifest [--rev REV]          (default REV: HEAD)
    scripts/studio-zone-check.sh zone [--rev REV] PATH...
    scripts/studio-zone-check.sh --self-test

`check`: reads the manifest at `--base`. Takes
`git diff --name-status -M <base> <head>` (a rename counts as both paths), drops `.studio/**`, reads
`.studio/overrides.json` at `--head` (missing file: no records) and `.studio/made.json` at `--head` (missing file: no
entries; a file that is not a JSON object whose values are strings: exit 3 with `made.json is not readable.`), and prints one line per problem:

    CORE <path>: changed, and Studio never changes the core
    WARNED <path> (<kind>): changed without an override
    REASON <id> (<path>): the override has no reason

A Warned finding is a whole-file Warned path (SP-3.1) or a construct (C1-C5) whose extraction differs between base and
head, or a `hand` finding (SP-3.2). It is met by a record with that `path` and `kind`, a `reason` that holds a letter
or a digit that shows (SP-4.2), and an `after` equal to the finding's value at the head: for a whole-file Warned path or `hand`, the sha256 of
the file's bytes (`deleted` for a deleted file); for C1-C5, the sha256 of the extraction written as a compact JSON
array of strings (as Python's `json.dumps(x, ensure_ascii=False, separators=(",", ":"))` and `serde_json::to_string`
write it): C1 one string (the empty string when the file has no `enum Route` block), C4 and C5 the multiset's members, each list sorted by code point; kind `bridge` joins its two constructs: the extraction is the two-element array `[<C2 block texts, sorted>, <C3 members, sorted>]` (an empty list is `[]`), written the same compact way. A record
approves only the content it names: a later change of that file and kind needs a new reason. A record whose path did
not change is not a problem (a file put back keeps its records). Last line:
`zone check: PASS (<n> files: <f> free, <w> warned with a reason)` or `zone check: FAIL (<k> problems)`.

`manifest`: the refusals of SP-3.1 against `cargo metadata --locked --no-deps --format-version 1` and
`cargo metadata --locked --format-version 1` (direct normal dependencies), plus: every `[funds] files` entry exists,
`screens` and `not_screens` are disjoint, every glob matches at least one tracked path. One line per problem
(`MANIFEST <reason>`), last line `manifest: PASS` or `manifest: FAIL (<k> problems)`. The reasons: first those of SP-7
(a file that is not TOML gives that one line only), then, in this order, each by entry number, directory, crate or id:
`zone[<n>] (<glob>) makes <path> <zone>, but <dir> is core` (`<path>` the first such tracked path in code-point order),
`<dir> is a workspace member but not a key of [crates]`, `<dir> is a key of [crates] but not a workspace member`,
`<crate> depends on [<names>] but [deps] says [<names>]` (names sorted, separated by `, `),
`<crate> is a key of [deps] but not a workspace crate`,
`funds file <file> does not exist` (`<file>` as listed), `<id> is in both [funds] screens and not_screens`,
`zone[<n>] (<glob>) matches no tracked path`.

`zone`: one line per path, as the engine's `zone` verb (SP-4.5), exit 0.

`--self-test`: builds a scratch repository in a fresh `mktemp -d` directory (removed on exit) under
`${STUDIO_ZONE_SCRATCH:-<repo>/target/studio-zone-selftest}` (created if missing; never `/tmp`) holding a minimal tree with the manifest's paths, and runs `check` on planted cases; prints `ok ST-n` or
`FAIL ST-n` per case and exits 0 only when every case gives its expected result. In every case but ST-14, ST-15 and ST-18, each changed Free file's
`.studio/made.json` entry is its sha256 at the head (as after a Studio edit), and a record's `after` is its finding's
value at the head unless the row says otherwise:

| case | planted | expected |
|---|---|---|
| ST-1 | a colour changed in a Free `.slint` file | PASS |
| ST-2 | a line changed in `crates/refugium-view/src/send/amounts.rs` | FAIL, a `CORE` line |
| ST-3 | `crates/mr-gui/src/shell.rs` changed, no record | FAIL, `WARNED ... (glue)` |
| ST-4 | as ST-3 with a record and a reason | PASS |
| ST-5 | as ST-3 with a record whose reason is `"  "` | FAIL, `REASON` and `WARNED` |
| ST-6 | a member added to a `global SendBridge` block in a Free file | FAIL, `WARNED ... (bridge)` |
| ST-7 | a string literal changed in `round/send.slint` | FAIL, `WARNED ... (funds-words)` |
| ST-8 | `Route.dashboard` changed to `Route.wallet` in a screen condition | FAIL, `WARNED ... (router)` |
| ST-9 | a record for a file that did not change | PASS |
| ST-10 | `studio-base.toml` changed in head | FAIL, `CORE studio-base.toml` |
| ST-11 | `manifest` with a `[[zone]]` entry making `crates/refugium-view/src/**` free | FAIL, a `MANIFEST` line |
| ST-12 | `navigate(Route.a)` changed to `navigate(Route.b)` in a button handler | PASS |
| ST-13 | a line changed in `crates/mr-gui/src/zero_free.rs`, with a record and a reason | FAIL, a `CORE` line |
| ST-14 | in `round/send.slint`, a `SendBridge` call moved by hand from one button's `clicked` to another's (no `made.json` entry) | FAIL, `WARNED ... (hand)` and no other `WARNED` line |
| ST-15 | `TICK_OVERWRITE_FAILED` reworded by hand in `crates/refugium-words/src/wizard.rs` (no `made.json` entry) | FAIL, `WARNED ... (hand)` |
| ST-16 | as ST-14, with the file's `made.json` entry its sha256 at the head | PASS |
| ST-17 | as ST-4, then `shell.rs` changed again with no new record (the record's `after` names the first change) | FAIL, `WARNED ... (glue)` |
| ST-18 | as ST-16, then another `SendBridge` call in `round/send.slint` moved by hand the same way (its `made.json` entry still names the ST-16 bytes) | FAIL, `WARNED ... (hand)` and no other `WARNED` line |
| ST-19 | as ST-7, with a record (`round/send.slint`, `funds-words`) and a reason | PASS |
| ST-20 | as ST-19, with the record's `after` the finding's value at the base | FAIL, `WARNED ... (funds-words)` |
| ST-21 | an `@image-url("...")` argument changed in `round/send.slint` | PASS |

**Who runs it.** (1) The engine's `build` runs `check --base <base> --head <version commit>` before cargo and refuses
on failure: stdout `Not built: the zone check failed.` then the problem lines. A build reads the saved version, not
the project's files, so when there is a `WARNED` line the advice depends on whether the version `<NAME>` is the
project as it is now (its `current` mark, rw:studio/engine/src/versions.rs:175@3cae2d6f). If it is, the last `WARNED`
line of each path is followed by `  To keep it, run: mr-studio confirm <path> --override "WHY"` and the last problem line by
`Then save the version again (mr-studio save "<NAME>") and build it.` If it is not, no `confirm` line is printed and
the last problem line is followed by one line: `This version is not the project as it is now. To keep these changes,
save what you have now as a version if you want it, run mr-studio load "<NAME>", then mr-studio confirm <path>
--override "WHY" for each path above, then save it again and build it.` A `CORE` line does not change this advice: `load` leaves the core file as the
project has it (SP-4.4), and the paths to confirm are those with a `WARNED` line. Under a `WARNED` path that `confirm` refuses, the line in place of
`To keep it` is `  <path> is a link or a repository of its own, and Studio cannot keep it. Take it away, and put a plain file
there if you need one.` or `  Only its file mode changed, and that cannot be kept. To put it back, run: mr-studio
revert-path <path>`. For a version that is not the project as it is now, such a path gets
`  <path> is a link or a repository of its own, or only its permissions changed; load leaves it as you have it now.`;
the last line then says `for each other path above`, and where no path is left to confirm it starts `To build it` and
names no `confirm`. When every problem is a `REASON` line, each is followed by
`  Write its reason in .studio/overrides.json, in record <id>.` (the current version, which then ends with the
`Then save the version again` line) or, for another version, by one last line `  Version “<NAME>” is not the project as
it is now. To see what to do, load it first, then build it again: mr-studio load "<NAME>"`. Exit 2 when a `CORE` line is among the
problems, else 3. A version saved before the newest source came in (`git merge-base --is-ancestor <base> <version commit>` fails) is refused before the check: stdout `Not built: version “<NAME>”
was saved before the newest wallet source came into the project. To build it, save what you have now as a version if you want it, run mr-studio load
"<NAME>", then save it again and build it.`, exit 1. The engine decides by the problem lines, never by the script's own exit status, and only when the check ran: when its last stdout line is `zone check: PASS (...)`, no problem line stands
before it and the exit is 0, or when that line is `zone check: FAIL (<k> problems)`, exactly `<k>` problem lines stand before it and the exit is 1. In
every other case (exit 2 or 3, any other exit, a signal, no last line, a script that cannot be read at the base commit) nothing is built, stdout is
`Not built: the zone check could not run (<reason>).`, `<reason>` being the script's last line of stderr, or `<zone_script> is not in the project's
base`, or, with nothing on stderr, `the zone check stopped without an answer`, and the exit is 1; an export then writes
`zone check: could not run` as its header line. (2) Every export (`todo`, `work-order`) runs it and writes its last line into the export's header. It stands directly after the export's build line; a FAIL does not stop the export.
An export, E-1 and E-8 check **the project's files as they are now**: a commit made for the check only, with `GIT_INDEX_FILE` set to a new
file, from the project's root: `git read-tree HEAD`, `git add -u -- .` (a changed tracked file anywhere, `Cargo.toml` too), `git add -A -- crates` (and `.studio` when it exists), `git write-tree`, `git commit-tree <tree> -p HEAD` (the
author settings of today's `snapshot`). No ref moves, no version is saved and the project's own index is not touched. A new file counts in every folder. In the folders the
source is built from, that includes the files git ignores and the source can read (by their endings: `rs`, `slint`, `toml`,
`svg`, `png`, `jpg`, `jpeg`, `ttf`, `txt`, `json`), though never one under an ignored `target` folder or one whose name
starts with a point. (3) The
wallet CI `policy` job runs `scripts/studio-zone-check.sh manifest` and `scripts/studio-zone-check.sh --self-test` on
every push (a `.github/` edit inside the P0 PR, said in its description).

## SP-9 Edge cases

- **E-1 A file moves zones in a core bump.** After a source merge moves the base, the engine runs the zone check
  (base = the new base, head = the project's files as they are now, SP-8 (2); never a saved version, which may be older than the merge). For each `WARNED` problem, Review shows
  `Now needs a reason: <path> is Warned in the newer source.` (for kind `hand`, the E-8 line instead) and the build is refused (exit 3) until
  `confirm <path> --override "WHY"` records one. For each `CORE` problem, Review shows
  `Now in the core: <path>. Take your edits back (revert-path) or ask the wallet team (a core work order was written).`,
  Studio writes one core work order per such path (`Asked in Studio: edits made before this file moved into the core`;
  one line `In the core: <path> (<crate>)`, with no line number; `What would change: see the edit`, plus the file's diff
  in a fenced block; and, in place of the `Why Studio did not make it:` line,
  `Why Studio cannot keep it: the newer wallet source puts this file in the wallet's core. Studio never changes the core.`), and the build is refused (exit 2) until `revert-path <path>`. A path that moved to Free keeps its records.
  A Warned file that the merge changed on both sides needs `confirm` again: its records name its bytes before the
  merge (SP-8).
- **E-2 An override with no reason.** Refused (SP-4.2), nothing written, exit 3. A record without a reason that reaches
  a saved version (written by hand) fails the zone check (`REASON`).
- **E-3 An agent run headless.** Exactly the CLI of SP-4.2 and SP-4.5: a Warned edit without `--override` exits 3 and
  changes nothing; with a reason it is made and recorded with `via: "cli"`; a Core edit exits 2 and writes the order.
  `STUDIO_NO_RUST_CHECK` (rw:studio/engine/src/main.rs:530@3cae2d6f) does not skip any zone step.
- **E-4 An old project made before the split.** Its base commit has no `studio-base.toml`. Studio opens it to look
  only: every verb that writes the project or its versions (those of SP-4.2, `revert-path`, `note`, `undo`, `redo`, `load`; not `save`), `zone`,
  `build` and the exports refuse with
  `This project was made from wallet source older than the zone map. Studio can show it but not change or build it. Make a new project to carry on; this one and its versions stay as they are.`
  and exit 1. The newest source goes into it only while it is untouched (SP-3.5); the base then moves and the project is a
  normal one. With any work in it, it stays look-only: Studio kept no `made.json` before the split, so after a join every edit Studio itself
  made in a Free file would read `Changed outside Studio`. `save` still works, so that edits not saved yet can be kept as a version.
  To look, the engine reads `studio/engine/old-base.toml`, built in with `include_str!`: a contract 1 manifest with the paths of bc15dcf5. It gives
  paths to the read verbs only, never a zone. `screens --json` gives `funds` as `null`, and the refusal of SP-5 does not apply.
- **E-5 An edit with Free and Core places at once** (a text "everywhere" where one place is Core): SP-4.4, nothing made.
- **E-6 An edit with several Warned findings**: one dialog (one reason), one record per finding.
- **E-7 Undo of a Warned edit**: its records go (SP-4.2); `revert-path` is itself an edit and can be undone, except on a Core path (SP-4.4).
- **E-8 A change made outside Studio** (SP-3.2, `hand`; judged at the same head as E-1). Review shows
  `Changed outside Studio: <path>. Studio cannot check this change part by part; say why to keep it.` and the build is
  refused (exit 3) until `confirm <path> --override "WHY"` records a reason or `revert-path <path>` puts the file back.
- **Which line Review shows.** The lines are computed each time Review is read, never stored. A `hand` finding: the E-8 line. Any other `WARNED`
  finding: the E-1 line when the path was not Warned at the base before the last merge (kept at the ref `refs/studio-base-before/<slug>`,
  written with the old base commit each time the base ref moves, also on opening, SP-3.5), else
  `Needs a reason: <path> is Warned and was changed without one.` A `CORE` finding: the E-1 line when an E-1 order names the path, else
  `Changed outside Studio, in the core: <path>. Studio never changes the core; take the change back (revert-path).`, with no order. One line per path
  and kind; an unchanged file has none.

## SP-10 The recon's open items, resolved

1. **Words location** (option A vs B): resolved by round 3 ("A words crate is good") and round 4 (funds-screen words
   Warned): option A, SP-2.2, with the move rule limiting it to items that compile alone. The literals left in Core
   files: SP-2.7.
2. **Own screens leaving the Route enum** (Route.ALL pinned by the round_screens test): resolved by round 4 ("skin-side
   registry by default; wiring into the real flow edits Route/router as a Warned edit"): SP-6; the test stays.
3. **Per-step funds status of Create and Restore**: resolved by the checked list of SP-5 (all 24 funds, as the recon
   advised); a property-level pass is not needed for zones.
4. **May Studio edit funds-screen words**: resolved by round 3 ("Yes, flagged for review") and round 4 (Warned): SP-3.6,
   SP-4.2.

## SP-11 Tests that change

### SP-11.1 Wallet

Path edits only (`join("ui")` becomes `join("../mr-gui-ui/ui")`, `join("ui/...")` becomes `join("../mr-gui-ui/ui/...")`,
`include_str!("../ui/...")` becomes `include_str!("../../mr-gui-ui/ui/...")`):

- rw:crates/mr-gui/tests/common/mod.rs:156@bc15dcf5 (`faces`)
- rw:crates/mr-gui/tests/dashboard_behaviour.rs:665@bc15dcf5 (`set_width`)
- rw:crates/mr-gui/tests/grid_behaviour.rs:330@bc15dcf5 (`GRID_SRC`), rw:crates/mr-gui/tests/grid_behaviour.rs:4167@bc15dcf5
  (test:crates/mr-gui/tests/grid_behaviour.rs::dashvis_move_soon_shield_ground_is_dark_on_paper@bc15dcf5)
- rw:crates/mr-gui/tests/moh_gui.rs:1751@bc15dcf5 (test:crates/mr-gui/tests/moh_gui.rs::moh_w_unix_1_approve_route_shows_no_unix_time@bc15dcf5)
- rw:crates/mr-gui/tests/motion.rs:917@bc15dcf5 (test:crates/mr-gui/tests/motion.rs::g4_disabled_ice_button_shows_not_allowed_cursor@bc15dcf5)
- rw:crates/mr-gui/tests/round_screens.rs:806@bc15dcf5, :2100, :4418, :7210 (`round_sources`, `look_of`,
  test:crates/mr-gui/tests/round_screens.rs::route_all_is_the_ui_route_enum@bc15dcf5)
- rw:crates/mr-gui/tests/screenshots.rs:25@bc15dcf5 (`render`)
- rw:crates/mr-gui/tests/selectable_drag.rs:286@bc15dcf5, :362
  (test:crates/mr-gui/tests/selectable_drag.rs::only_wallet_reordering_changes_mouse_drag_pan@bc15dcf5)
- rw:crates/mr-gui/tests/selection_paste.rs:117@bc15dcf5 (test:crates/mr-gui/tests/selection_paste.rs::selectable_text_middle_click_keeps_value@bc15dcf5)
- rw:crates/mr-gui/tests/theme_tokens.rs:16@bc15dcf5 (`ui_dir`)
- rw:crates/mr-gui/tests/w2_sitting_wiring.rs:839@bc15dcf5 (test:crates/mr-gui/tests/w2_sitting_wiring.rs::continue_sitting_callback_gone_command_names_approval@bc15dcf5)

Meaning kept, list of places widened:

- rw:crates/refugium-view/tests/moh_walk.rs:276@bc15dcf5 (test:crates/refugium-view/tests/moh_walk.rs::moh_texts_name_root_1_and_seed_pages@bc15dcf5):
  the scanned directories become `refugium-view/src`, `refugium-words/src`, `refugium-bridge/src`, `mr-gui/src`,
  `mr-gui-ui/ui` (the old `mr-gui/ui` no longer exists and `read_dir` would panic).
- rw:crates/refugium-view/tests/w2_sitting.rs:69@bc15dcf5 (test:crates/refugium-view/tests/w2_sitting.rs::w2_sitting_deleted@bc15dcf5):
  also refuses `crates/mr-gui-ui/ui/sitting.slint`.
- Source-reading tests read the concatenation of the words file and the remaining `texts.rs`:
  rw:crates/mr-gui/tests/grid_behaviour.rs:2862@bc15dcf5 (test:crates/mr-gui/tests/grid_behaviour.rs::grid_variant_explainer_cites_boards@bc15dcf5;
  path `../../refugium-view/src/dashboard/grid/texts.rs` plus `../../refugium-words/src/grid.rs`),
  rw:crates/refugium-view/tests/moh_restore.rs:231-233@bc15dcf5 (test:crates/refugium-view/tests/moh_restore.rs::moh_restore_page_named_and_headlined@bc15dcf5),
  rw:crates/refugium-view/tests/w2_sitting.rs:2255@bc15dcf5 (test:crates/refugium-view/tests/w2_sitting.rs::w2_texts_unique@bc15dcf5),
  rw:crates/refugium-view/tests/w2_sitting.rs:5083@bc15dcf5 (test:crates/refugium-view/tests/w2_sitting.rs::rv_sitting_page_texts_new_w2_si@bc15dcf5).
- rw:crates/refugium-node/tests/jobs.rs:646@bc15dcf5 (test:crates/refugium-node/tests/jobs.rs::no_timer_in_node_or_models@bc15dcf5):
  also scans `crates/refugium-words/src` and `crates/refugium-bridge/src` (the assertion `files.len() > 10` stays).

No other wallet test changes; `scripts/check-unwrap-deny.sh` needs none (it walks `crates/*/Cargo.toml`).

### SP-11.2 Studio engine (`studio/engine/tests/real_source.rs`, branch studio/screens-p3)

- `project()` (rw:studio/engine/tests/real_source.rs:30@3cae2d6f) copies `crates/mr-gui-ui/ui`, `crates/mr-gui/src`,
  `crates/refugium-view/src`, `crates/refugium-words/src`, `crates/refugium-bridge/src` and `studio-base.toml`.
- test:studio/engine/tests/real_source.rs::a_new_screen_is_one_of_your_screens_and_undo_gives_back_every_byte@3cae2d6f:
  asserts the registry line in `host.slint` and that `route.rs` and `shell.rs` are byte-equal to before (replacing the
  `ALL: [Route; 28]` and conversion assertions at :1513-1525).
- test:studio/engine/tests/real_source.rs::deleting_a_new_screen_gives_back_the_source@3cae2d6f,
  test:studio/engine/tests/real_source.rs::a_button_wired_to_a_screen_of_yours_opens_it_and_deleting_it_unwires_and_flags@3cae2d6f,
  test:studio/engine/tests/real_source.rs::renaming_a_screen_changes_every_name_and_keeps_its_wiring_and_notes@3cae2d6f,
  test:studio/engine/tests/real_source.rs::back_goes_back_through_every_screen_it_came_through@3cae2d6f:
  `YourScreens.open("<id>")` and the string back slots instead of Route values.
- test:studio/engine/tests/real_source.rs::wiring_is_flagged_when_the_button_did_work@3cae2d6f: without `--override`
  the edit is refused (Warned, `bridge`); with a reason it is made and the record is in `overrides.json`.
- test:studio/engine/tests/real_source.rs::hiding_a_warning_is_flagged_and_showing_it_takes_the_flag_away@3cae2d6f:
  the same for `warning-hidden`.
- test:studio/engine/tests/real_source.rs::program_text_changes_here_and_everywhere@3cae2d6f: uses a Free words file
  (`refugium-words/src/shell.rs`) for "here"; a Warned and a Core place get the new rows of SP-12.
- test:studio/engine/tests/real_source.rs::a_work_order_on_a_funds_screen_says_look_only@3cae2d6f: its assertions on
  `export::funds` (:2982-2983) become assertions on the manifest's list (round-send funds, tour not).
- test:studio/engine/tests/real_source.rs::names_the_program_reads_by_are_not_offered_as_words@3cae2d6f: walks
  `words.dirs` instead of the two literal directories (:934).

## SP-12 TRACE rows

Names are exact. RED: each runs and fails on the P0 base for the stated reason, before its GREEN; the invariant rows
`p0_goldens_untouched` and `p0_literals_unchanged` instead show RED on a planted change (one golden byte changed; one
literal edited in a scratch copy) and pass on the base.

| row | where | rule | expected |
|---|---|---|---|
| `p0_skin_ui_lives_in_mr_gui_ui` | wallet, refugium-view tests | SP-2.1 | `crates/mr-gui-ui/ui/app.slint` exists, `crates/mr-gui/ui` does not |
| `p0_words_crate_has_no_dependency` | wallet, zone check `manifest` | SP-2 | `manifest: PASS`; RED: no `[deps]` match (crate missing) |
| `p0_route_lives_in_bridge` | wallet | SP-2.3 | `refugium_bridge::route::Route::ALL.len() == 28` and `refugium_view::route::Route` is the same type |
| `p0_literals_unchanged` | wallet script (SP-1 item 3) | SP-1 | the two multisets are equal |
| `p0_goldens_untouched` | wallet script | SP-1 | `git diff --name-only <base> -- crates/mr-gui/tests/goldens` prints nothing |
| `p0_host_is_empty_and_hidden` | wallet gui_tests | SP-6 | `YourScreens.current` is `""` at start and no `YourScreensHost` element exists in the tree |
| `zone_self_test_catches_every_plant` | wallet CI `policy` | SP-8 | `--self-test` prints `ok ST-1` .. `ok ST-21`, exit 0 |
| `words_in_bridge_are_found` | Studio engine | SP-7.1 | `find "Plates"` lists a place in `crates/refugium-bridge/src/route.rs`; `text` there without `--override` exits 3 (kind `route`) |
| `zone_of_every_path_matches_the_table` | Studio engine | SP-3.4 | `zone` gives the zone and kind of every row of SP-3.4 (one path per row; for the construct rows, a plant of that construct in `bridge.slint` or `shell.slint` is a finding of that kind, and `zone` of the file stays `free`) |
| `zone_engine_and_script_agree` | Studio engine | SP-3.2 | for the ST-1..ST-20 trees, the engine's findings and `after` values equal the script's |
| `warned_edit_without_reason_is_not_made` | Studio engine | SP-4.2 | exit 3, the two lines, file bytes unchanged |
| `warned_edit_with_reason_is_recorded` | Studio engine | SP-4.2 | record fields in order, `via: "cli"` |
| `override_with_blank_reason_is_refused` | Studio engine | SP-4.2 | exit 3, `Not made: an override needs a reason. Say why after --override.` |
| `warning_reworded_is_warned` | Studio engine | SP-3.3 | `text` on `TICK_OVERWRITE_FAILED` (`crates/refugium-words/src/wizard.rs`, Free) with `ok`: without `--override` exit 3 and no byte changed; with a reason made, one record of kind `warning-words`. RED on 3cae2d6f: made, exit 0, a flag only |
| `undo_takes_the_override_record_away` | Studio engine | SP-4.2 | after Undo `overrides.json` is as before |
| `core_edit_writes_a_core_work_order` | Studio engine | SP-4.4 | exit 2, the two lines, `core-order.md` with the text of SP-4.4 |
| `overrides_show_in_report_and_exports` | Studio engine | SP-4.3 | the three sections with the record's line |
| `funds_screens_come_from_the_manifest` | Studio engine | SP-5 | `screens --json`: `funds` true for the 40 (SP-5), false for the 29; the 14 and the 7 as listed |
| `unclassified_screen_refuses_the_project` | Studio engine | SP-5 | exit 1 with the text of SP-5 |
| `your_screen_registers_skin_side` | Studio engine | SP-6 | only `ui/yours/**` changes; route.rs, shell.rs, bridge.slint byte-equal |
| `promote_screen_is_warned_and_registers_route` | Studio engine | SP-6 | without reason exit 3; with a reason one record per (path, kind) finding (5; 7 on the first promote, which also writes `ui/yours/back.slint`) and today's edits |
| `build_refuses_on_zone_check_failure` | Studio engine | SP-8 | `Not built: the zone check failed.`, exit 2 for CORE, 3 for WARNED |
| `build_advice_can_be_followed` | Studio engine | SP-8 | a hand edit saved as `v1`: `build v1` prints the `confirm` line and `Then save the version again (mr-studio save "v1") and build it.`; after one more edit, the `This version is not the project as it is now.` line and no `confirm` line; each followed as printed, `build v1` gets past the zone check |
| `hand_reworded_warning_refuses_build` | Studio engine | SP-3.2, SP-8 | `TICK_OVERWRITE_FAILED` reworded in `crates/refugium-words/src/wizard.rs` by a plain file write: `build` exits 3 with `WARNED crates/refugium-words/src/wizard.rs (hand)`; after `confirm` with a reason the zone check's last line is PASS |
| `studio_edit_does_not_take_in_a_hand_edit` | Studio engine | SP-3.2 | a plain file write to `round/send.slint`, then `style` on that file: its `made.json` entry is unchanged and the zone check still gives `WARNED ... (hand)` |
| `record_approves_only_its_content` | Studio engine | SP-8 | a line of `crates/mr-gui/src/save_load.rs` changed by a plain file write and confirmed with a reason (PASS), then another line changed: `WARNED crates/mr-gui/src/save_load.rs (secret)` |
| `zone_move_needs_confirm` | Studio engine | SP-9 E-1 | the Review line, build exit 3, `confirm` clears it |
| `old_project_is_look_only` | Studio engine | SP-9 E-4 | the E-4 text, exit 1, nothing changed |
| `manifest_from_base_not_tree` | Studio engine | SP-3.5 | editing the working tree's `studio-base.toml` changes no zone (`zone` output unchanged); committed into the project branch by plain git, `check --base <base> --head HEAD` reports `CORE studio-base.toml` |

## SP-13 Build impact (each item one FOLLOWUPS `owed-to-build` line, proposed in the report)

- B-1 Create `crates/refugium-words` by the move rule; re-exports in the 10 `texts.rs` files and `variants.rs`.
- B-2 Create `crates/refugium-bridge`; move `route.rs`; re-export in refugium-view `lib.rs`.
- B-3 Move `crates/mr-gui/ui` to `crates/mr-gui-ui/ui`; `build.rs`, `lib.rs` comment, `flake.nix`, the two comments
  (SP-2.6); the SP-11.1 path edits.
- B-4 Ship `ui/yours/host.slint`, the two `shell.slint` lines and the `app.slint` export line (SP-6).
- B-5 `studio-base.toml` v0 (SP-7) at the wallet root.
- B-6 `scripts/studio-zone-check.sh` with its self-test (SP-8), its catalogue row, and the `policy` job lines.
- B-7 Engine `zones.rs`: manifest reading from the base commit, the lookup (SP-3.1), constructs C1-C5 (SP-3.2), the
  engine-only kinds (SP-3.3), `refs/studio-base/<slug>`, `.studio/made.json` and the `hand` finding (SP-3.2).
- B-8 Engine: every SP-7.2 coupling point reads the manifest.
- B-9 Engine: Warned dialog flow, `--override`, `overrides.json`, Undo, the Core refusal and core work orders, exit codes
  2 and 3, verbs `zone`, `overrides`, `confirm`, `revert-path`, the record's `after`, and mr-studio's HELP text.
- B-10 Engine: `funds()` deleted, the manifest list, `screens --json` `funds` field, the unclassified-screen refusal.
- B-11 Engine: the skin-side registry, `YourRoutes` rename, `promote-screen`.
- B-12 The two P0 checks of SP-1 item 3 as scripts in the wallet repo (`p0_literals_unchanged`, `p0_goldens_untouched`).
- B-13 Window: the Warned dialog, Review groups `Overrides` and `Core work orders`, the promote button.
- B-14 Build report, work order and to-do sections (SP-4.3); the zone check line in exports.
- B-15 Edge cases E-1, E-4 and E-8 (SP-9).
- B-16 Studio README: the zones, the overrides, the new verbs and exit codes (its sections 3, 4, 10 and the agent
  section).
- B-17 The SP-11 test changes on both sides.
- B-18 Words out of Core files (SP-2.7): the moves, the kept list with the words test's markers in the build report; its own PR, the last
  of P0. Before it, at S1, Studio's Rust text index takes each `<...>` placeholder as a filled-in value (SP-2.7).

## SP-14 STOP items (decided by the architect, 2026-12-20)

- **STOP-1 Words in Core files.** Decided: Core paths stay Core, also for one literal; a words edit there gets a core
  work order until B-18 moves the shown words into refugium-words, inside P0 (SP-2.7).
- **STOP-2 Rewording a warning on a non-funds Original screen.** Decided: Warned, kind `warning-words` (SP-3.3); on Your
  screens it stays a flag.
- **STOP-3 Secret- and node-handling glue.** Decided: 10 files of `crates/mr-gui/src` are Core and 4 are Warned with the
  kind `secret` (SP-2.4, SP-7.1 entries 13 to 26).
- **STOP-4 Over-flag screens with possible funds content.** Decided: `dialog/sitting-guide` is funds;
  `dialog/mint-question` is not (SP-5).

## SP-15 What this spec does not decide or cover

The fixture base and the Studio repo; licence files; the per-screen bridge model types; moving Studio's app, sample
data and patches; signing or verifying manifests (the zone check is an integrity label for honest agents and their
reviewers, not a defence against someone who edits their own clone or Studio's records under `.studio/`); contrast or z-order checks
(for a warning, SP-3.3 asks about any new look and about a picture laid over it, and measures nothing); Windows/macOS.

## SP-16 The spec gate

`scripts/spec-gate-studio-p0.sh <stage> SPEC` re-checks, at the pinned commits, every `rw:` cite (file exists, lines
inside it), every `test:` cite (`fn <name>(` in that file), the measured counts of SP-2 and SP-3.2, the screen lists
of SP-5 (37 + 29 = 66, disjoint, the 14 inside the 37, the 7 inside the 29) and the STOP numbering. Stage `cases` checks
that the self-test rows of SP-8 run ST-1 .. ST-n without a gap and that the TRACE row
`zone_self_test_catches_every_plant` names ST-n. `all` compares the screen lists with the engine's ids only when a
SCREENS file is given. It states what it does not cover in its header.
