**⚠ 1 Important (I-1): Build my own runs every "today" rule at 1970-01-01 in the shipped app; a refused lock can be dropped from the minted template.**

# Whole-diff review: W14S2 S4 build (rw#71), slice 1

Reviewer: slice 1 (executed advice, design/threat). Target build/w14s2-s4 @ 3bd9fbc. First-round review (not a re-review).
Scratch: /scratch/cache/whole-diff-w14s2-s4/s1/

## Findings (appended as found)

### I-1 (Important): the GUI never gives the model a clock, so every "today" rule runs at 1970-01-01

- Where: `crates/refugium-view/src/create/mod.rs:617` (`now: 0` in `CreateModel::new`), `:1105` (`set_now`, the only writer of `now`); `crates/mr-gui/src/create_round.rs:104` (`model: CreateModel::new()`); `grep -rn set_now crates/mr-gui/src` finds nothing. Every test calls `m.set_now(NOW)` (`tests/create_menu.rs` `alice_only`, `world`), so no row sees the shipped state. PLAN_w14s2_s4.md:42 says "the plan reads it from the computer's clock passed into the model"; in the shipped app nothing passes it.
- Failure (run, `/scratch/cache/whole-diff-w14s2-s4/s1/out/clock0_*.txt`, a model built as mr-gui builds it):
  - A Not before Date of "2020-01-01" on "Multisig: Dave alone" and "2021-01-01" on a Primary heir path are **accepted** (`field_refusal` = None). SPEC S4-5's table requires "after today" for that field.
  - The empty Secondary heir Date refusal reads "Enter a date as YYYY-MM-DD, from **1971-04-03** to 2038-01-19: …". That is a wrong date shown to the holder.
  - The card mints: step 3 and "What Mint makes" say "from 2020-01-01 (UTC)" and "Secondary heir: Bob alone, from 2030-01-01 (UTC) …". mr anchors the refuge's `delta-seconds` epochs at 2020-01-01 and moves the first receivable epoch to 7. So the minted lines say "from 2026-12-30" and "from **2036-12-30**". The Secondary heir date the holder chose moves almost 7 years later. The only reason is a typo'd past date on another path that the wallet should have refused.
  - No funds open early, because mr's epoch lead saves that. Still, the spec's refusal does not refuse, and the shown summary differs from the minted card by years.
- Fix:
  1. In `CreateModel::new` (mod.rs:617), set `now` from the system clock: `now: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())`. Keep `set_now` for tests.
  2. In mr-gui's refresh of the Create page (create_round.rs), call `model.set_now(SystemClock.now())` before the page model is rebuilt, so a session that crosses 00:00 UTC judges dates again.
  3. Because a date can then start to refuse while step 5 is open, make `mint_gate` (mod.rs:2939) and the path call return the refuges gate's reason when `entry == BuildMyOwn && !self.refuges_gate().enabled`. Without this, `fragment` drops a refused lock from the template (`derive.rs` `after_value` → None → no `after()`), and the step 5 Mint would mint the path as "any time".
     Observed (scratch row `rv_refused_lock_dropped`: Alice Multisig, Not before 2026-10-10 at NOW = 2026-10-03, then `set_now(NOW + 400 days)`): `refuges_gate` goes from enabled to "Spending path 1 of Vault: Enter a date as YYYY-MM-DD, after today and no later than 2038-01-19.", and `shapes_text` goes from `template wsh(and_v(v:pkh(@0),after(1791590400)))` / `delta-seconds 31536000` to `template wsh(pk(@0))`. `mint_gate` (mod.rs:2939-2957) checks only the job, the other-cards tick, first-word ticks, records and Synced, so nothing stops that template from reaching mr.
- RED row (run as printed in a scratch clone at 3bd9fbc; appended to `crates/refugium-view/tests/create_menu.rs`; `cargo nextest run --locked -p refugium-view --test create_menu -E 'test(=s4_model_reads_the_clock)'`):
  ```rust
  #[test]
  fn s4_model_reads_the_clock() {
      use refugium_view::create::menu::path::{Field, NbMode, PathKind};
      let mut m = CreateModel::new();
      assert!(m.choose_build_my_own());
      let a = m.people()[0];
      let v = m.add_refuge(refugium_view::create::menu::Band::Vault).unwrap();
      let p = add_path(&mut m, v, &[a], PathKind::Multisig);
      m.set_nb_on(p, true);
      m.set_nb_mode(p, NbMode::Date);
      m.set_field(p, Field::NotBefore, "2020-01-01");
      assert_eq!(
          m.field_refusal(p, Field::NotBefore).as_deref(),
          Some("Enter a date as YYYY-MM-DD, after today and no later than 2038-01-19.")
      );
  }
  ```
  Observed: `FAIL … left: None right: Some("Enter a date as YYYY-MM-DD, after today and no later than 2038-01-19.")`.


### Probes that conform (no finding)

- **One kit per role** (bmo_multi_roles: Alice Creator; Bob Co-signer+Heir; Carol Heir+Executor; Dave Co-signer+Executor; Eve Executor only; four refuges, Vault with 5 paths incl. a Secondary heir and a 3-to-1 Decaying multisig; signet words bacon/flag/gas/slice/summer/they/zebra). mr minted 8 kits = "What Mint makes" "8 kits". The installed `mr` 0.1.0-alpha.1 (93643997) CLI on the dumped shapes/args gives the same set id and digest as the in-process mint (example_vault 476bb4aca6c5daac / 9d750f558597d235; bmo_multi_roles 6e79df111dbf700e / 4906de4b58f35af3 with `--hot-cold-seed`; clock0_past_date). Who-is-who tokens match mr's.
- **Creator never spends -> warned, not refused**: refuge "Middle 2" (Bob+Dave only) shows Warning D, the refuges gate stays enabled, and Mint mints; mr's own warning is carried into the minted warnings.
- **Secondary heir Not before cannot be unticked**: `set_nb_on(p,false)` is refused by the model (`nb_locked`), and the UI TickBox is `enabled: root.part.enabled`, fed `!model.nb_locked(p)` (create_round.rs:939).
- **Executor removed after an heir chose "kept by" them** (rv_executor_gone): step 2's gate does not wait, step 3's card says "Bob's card: no way of keeping it is chosen (step 2)", the request carries `heir1=executor:`, and Mint shows mr's refusal "mr: `--heir-card` value 1: the executor names no helper role …" in `mint_shown()`. That is today's rule as written at SPEC_ui:4542-4546 [D24-E33 (8)] and D24-E34 (6), so it fails closed as specified.
- hot_cold consent label names the right seed (Alice's) and mr requires the consent; the W84 sentence appears for an heir who is also an Executor.

## Minors and Nits

- M-1: step 6 kit cards of a person with two roles are all titled "<name>'s kit" (two "Bob's kit", two "Carol's kit", two "Dave's kit" in bmo_multi_roles); they differ only in their role line, and the count lines list seat names that themselves contain ", key 1"/", key 2", so a comma-joined list reads ambiguously ("Alice's seed, key 1, Bob's seed, key 2"). Fails closed (labels only); the holder can still tell kits apart by role line.
- N-1: Cargo.toml comments above the mr-codec pin and the miniscript patch still say "mnemonic-refugium master d954848b (PR 146…)" / "Repeated exactly from mnemonic-refugium's workspace (d954848b)" though the rev is now 93643997 (the patch rev ff4732e5 does match mr at 93643997).

First-round review: no previous fix commit, so 0 of these C/I/M/N came from a fix round.

0 / 1 / 1 / 1
