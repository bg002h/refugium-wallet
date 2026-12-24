// Appended to the upstream whole-window test driver by run.sh. Reuses its
// AccessKit selectors; no screenshots or transcript snapshots of private data.
mod fresh_operator {
    use super::*;
    use serde_json::{json, Value};
    use std::io::{Read, Write};

    type Window = Harness<'static, MnemonicGuiApp>;

    fn profile_window(path: &Path) -> Window {
        let app = MnemonicGuiApp::new_headless(AppState::detect_all(), None, Some(path.to_owned()));
        Harness::builder()
            .with_size(egui::Vec2::new(920., 720.))
            .with_pixels_per_point(2.)
            .with_max_steps(64)
            .build_state(|ctx, app: &mut MnemonicGuiApp| app.ui(ctx), app)
    }

    fn public_surfaces(h: &Window, secret: &str) {
        // The seed input fields (the slot value, restore's --from) show what the
        // holder typed (gui seed-visible, owner ruling 2026-12-09), in the field
        // node and its text-run child;
        // every other surface must not carry it.
        let mut seed_fields = Vec::new();
        if h.query_all_by_label("@").next().is_some() {
            seed_fields.push(slot_row_widget(h, "@", 0, Role::TextInput).id());
        }
        if h.query_all_by_label("--from").next().is_some() {
            seed_fields.push(on_row_of(h, "--from", Role::TextInput, 0).id());
        }
        let hit = h
            .query_all_by(|n: &Node<'_>| {
                !std::iter::successors(Some(n.clone()), |a| a.parent())
                    .any(|a| seed_fields.contains(&a.id()))
                    && (n.label().is_some_and(|s| s.contains(secret))
                        || n.value().is_some_and(|s| s.contains(secret)))
            })
            .next()
            .is_some();
        assert!(!hit, "secret canary appeared on a GUI surface");
        if let Some(output) = &h.state().last_run {
            assert!(
                !output.argv.iter().any(|s| s.contains(secret)),
                "secret appeared on child argv"
            );
            assert!(
                !String::from_utf8_lossy(&output.stderr).contains(secret),
                "secret appeared on stderr"
            );
        }
    }

    fn finish(h: &mut Window, path: &Path, secrets: &[&str]) {
        h.get_by_label("Clear result").click();
        h.run();
        assert!(
            h.state().last_run.is_none(),
            "Clear result did not clear the run"
        );
        for s in secrets {
            public_surfaces(h, s);
        }
        eframe::App::on_exit(h.state_mut());
        let saved = std::fs::read_to_string(path).expect("profile was never saved");
        assert!(serde_json::from_str::<Value>(&saved).is_ok());
        for s in secrets {
            assert!(
                !saved.contains(s),
                "profile retained private input or output"
            );
        }
    }

    fn dropdown(h: &mut Window, flag: &'static str, label: &str) {
        on_row_of(h, flag, Role::ComboBox, 0).click();
        h.run();
        h.get_by_label(label).click();
        h.run();
        close_popup(h);
    }

    fn json_output(h: &mut Window) {
        on_row_of(h, "--json", Role::CheckBox, 0).click();
        h.run();
    }

    fn capture(h: &mut Window, secret: &str, success: bool) -> Value {
        h.get_by_label("Run").click();
        h.run();
        assert!(
            h.query_all_by_label("Confirm secret-bearing run")
                .next()
                .is_some(),
            "secret confirmation missing"
        );
        public_surfaces(h, secret);
        modal_scoped_run_button(h).click();
        h.run();
        let result = h
            .state()
            .last_run
            .as_ref()
            .expect("GUI did not record a completed run");
        public_surfaces(h, secret);
        if !success {
            assert!(
                result.exit_code.is_some_and(|code| code != 0),
                "invalid entropy accepted"
            );
            assert!(
                result.stdout.is_empty(),
                "refused command produced an artifact"
            );
            return Value::Null;
        }
        assert!(result.exit_code == Some(0), "GUI child failed");
        serde_json::from_slice(&result.stdout).expect("GUI child did not return JSON")
    }

    fn issue(entropies: &[Value]) -> Value {
        let dir = tempfile::tempdir().unwrap();
        let profile = dir.path().join("state.json");
        let mut h = profile_window(&profile);
        dropdown(&mut h, "--network", "regtest");
        // The GUI presets no scheme: choose it, as a holder does.
        dropdown(&mut h, "--scheme", "bip84");
        slot_row_widget(&h, "@", 0, Role::ComboBox).click();
        h.run();
        h.get_by_label("entropy").click();
        h.run();
        close_popup(&mut h);
        json_output(&mut h);
        let mut bundles: Vec<Value> = Vec::new();
        for (i, entropy) in entropies.iter().enumerate() {
            let entropy = entropy.as_str().unwrap();
            let node = slot_row_widget(&h, "@", 0, Role::TextInput);
            node.focus();
            h.run();
            if i > 0 {
                h.press_key_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
                h.run();
            }
            slot_row_widget(&h, "@", 0, Role::TextInput).type_text(entropy);
            h.run();
            assert!(
                h.state().form_state["mnemonic:bundle"].slots.rows[0].value == entropy,
                "typed entropy did not replace the previous slot"
            );
            let result = capture(&mut h, entropy, true);
            public_surfaces(&h, result["ms1"][0].as_str().unwrap());
            assert!(result["network"] == "regtest" && result["template"] == "bip84");
            for previous in &entropies[..i] {
                public_surfaces(&h, previous.as_str().unwrap());
            }
            for previous in &bundles {
                public_surfaces(&h, previous["ms1"][0].as_str().unwrap());
            }
            bundles.push(json!({"ms1": result["ms1"], "md1": result["md1"]}));
        }
        let last = entropies.last().unwrap().as_str().unwrap();
        slot_row_widget(&h, "@", 0, Role::TextInput).type_text("f");
        h.run();
        assert!(h.state().form_state["mnemonic:bundle"].slots.rows[0].value == format!("{last}f"));
        capture(&mut h, last, false);
        let mut canaries: Vec<_> = entropies.iter().map(|v| v.as_str().unwrap()).collect();
        canaries.extend(bundles.iter().map(|v| v["ms1"][0].as_str().unwrap()));
        finish(&mut h, &profile, &canaries);
        json!(bundles)
    }

    fn restore(kit: &Value) -> Value {
        let dir = tempfile::tempdir().unwrap();
        let profile = dir.path().join("state.json");
        let mut h = profile_window(&profile);
        combo_select_subcommand(
            &mut h,
            "Restore (re-derive a wallet export from a source)",
            "restore",
        );
        dropdown(&mut h, "--network", "regtest");
        // The keyed descriptor cards own the scheme.
        dropdown(&mut h, "--scheme", "(none)");
        for chunk in kit["md1"].as_array().unwrap() {
            add_row_button_of(&h, "--md1").click();
            h.run();
            md1_row_inputs(&h)
                .into_iter()
                .last()
                .expect("missing md1 input")
                .type_text(chunk.as_str().unwrap());
            h.run();
        }
        let card = kit["ms1"][0].as_str().unwrap();
        // --from is a free-form text field on this route. Its secret-source
        // classifier shows the value as typed (gui seed-visible) and protects
        // it in the child invocation.
        let field = on_row_of(&h, "--from", Role::TextInput, 0);
        field.type_text(format!("ms1={card}"));
        h.run();
        json_output(&mut h);
        let restored = capture(&mut h, card, true);
        finish(&mut h, &profile, &[card]);
        restored
    }

    #[test]
    fn operate_gui() {
        let mut request = Vec::new();
        std::io::stdin().read_to_end(&mut request).unwrap();
        let request: Value = serde_json::from_slice(&request).unwrap();
        let result = match request["phase"].as_str().unwrap() {
            "issue" => issue(request["entropies"].as_array().unwrap()),
            "restore" => restore(&request["kit"]),
            _ => panic!("unknown operator phase"),
        };
        let mut out = std::io::stdout().lock();
        out.write_all(b"\nDRILL_REPLY ").unwrap();
        serde_json::to_writer(&mut out, &result).unwrap();
        out.write_all(b"\n").unwrap();
    }
}
