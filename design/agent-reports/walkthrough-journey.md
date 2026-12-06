# Brian and Liz journey test

Reviewed wallet 59e4825a and helper c592759d6. The checked-in test that comes closest is `scripts/offline-sitting-journey.py BIN root`. It uses the GUI's real CreateModel and command arguments, launches the actual sitting binary in a real Alacritty terminal under isolated Xvfb, photographs the QR display, and imports the public handback into a fresh desktop model. It independently restores from photographs and compares two receive and two change addresses. The default test draws disposable entropy and stores photographs in a private temporary directory on tmpfs.

The existing root run creates a custom Vault for Brian and Robin, chooses a root password, and views both holders' kits without rescanning them. The reference drill does not exercise the actual Slint GUI buttons. The public demo explicitly tests partial, duplicate and repaired records only for independent seeds. Its current repair case accepts a successful result immediately after correcting the damaged record. These are important differences from the requested journey.

## Journey additions

- Use an owner-heir preset and rename the existing preset people Brian and Liz in `crates/refugium-view/tests/w2_sitting.rs::offline_sitting_journey`. Check Middle's membership, B and C, both sources and absence of any prechecked sibling acknowledgment. Preserve other layouts' password/refusal coverage.
- Add these names to the script assertions and choose No for the root and B in the preset layout. The wrong-password negative case in that layout needs a different stimulus, e.g. a valid unrelated seed, since sending a wrong password conditionally when none is set will submit exactly the good case.
- Capture the actual creator display. Decode the captured records to submit them in shuffled order with an exact duplicate, one missing entry, and an injured m*1 entry. Assert missing/corrected statuses and absence of handback, rescan the original correct record, then prove the success banner and exactly-once handback. Test optional kit verification explicitly if enabled.
- Independently exercise the actual Slint UI: select Owner and heir, enter Brian and Liz, check the Middle path editor/cancel, progress from step 4 via the single primary action, and confirm that the normal route supplies the approval to the terminal. The local `.build/offline-journey-tools/native-preset.py` provides an Xvfb click/OCR harness, but only reaches the second preset picker in its existing form. A model run alone does not establish correct button visibility or helper resolution.

## Build and install

The release cache is `/scratch/code/codex-tmp/.build/install-head.KDejlo8y`. Use `target-wallet` there as CARGO_TARGET_DIR for wallet `cargo build --locked --release --bin mr-gui --bin mr-finalize-sitting` and `target-cli` for sibling mnemonic-refugium `cargo build --locked --release --bin mr-sitting`. The two builds share the machine's 24-core budget. Cargo tests use the test profile.

The local installer `/scratch/code/codex-tmp/.build/offline-journey-tools/install-set.py` expects committed clean checkouts, validates GUI/helper revision strings, stages all three executables and updated build/SHA manifests, then atomically exchanges the binary directories. The pre-change installed SHA manifest checked successfully. Run the added journey against the installed binaries with a freshly compiled wallet test driver. Do not reuse an old w2_sitting test executable.

This design investigation ran the journey's argument parser, checked tool availability and the installed manifest, and inspected the current script, driver and installer. It did not execute the proposed changes.
