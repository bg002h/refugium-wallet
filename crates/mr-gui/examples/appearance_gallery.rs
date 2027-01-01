//! Render one native design and palette with synthetic wallets and an offline node.
//! Example: `cargo run -p mr-gui --example appearance_gallery -- design/appearance-gallery/Map-Paper Map Paper`.
//! The gallery index reads sibling directories named `<Design>-<Palette>`.
use mr_gui::ui::{AppWindow, BalanceBridge, GridBridge, HelpBridge, Route, ShellBridge, Theme};
use mr_gui::{screenshot, shell};
use slint::{ComponentHandle, Model};
use std::{path::Path, rc::Rc};
fn multi_read(
    names: &[&str],
    funded: &[(usize, u64, u64)],
) -> refugium_view::dashboard::grid::GridRead {
    use refugium_view::balance::FirstEpoch;
    use refugium_view::dashboard::grid::{GridCoin, GridRead, GridWallet};
    use refugium_view::epoch::EpochValues;
    let tip = 1_302_560_i64;
    let mut wallets = vec![];
    for k in 0..names.len() {
        for e in 0..3_u64 {
            let h = tip + 52_560 * (e as i64 - 1) + 1_000 * k as i64;
            let digits = h.to_string();
            let mut h_text = String::new();
            for (i, ch) in digits.chars().enumerate() {
                if i > 0 && (digits.len() - i).is_multiple_of(3) {
                    h_text.push(',');
                }
                h_text.push(ch);
            }
            wallets.push(GridWallet {
descriptor:String::new(),
                k,
                e,
                s: 0,
                label: format!(
                    "member ({e}, 0) [card 0011aabb]: chain 0, change chain 1; @0 any time; @1 from height {h_text} (estimated between 2034-11-27 and 2035-05-26); shape {k} (id 0102030{k})"
                ),
                coins: funded
                    .iter()
                    .filter(|f| f.0 == k && f.1 == e)
                    .map(|f| GridCoin {
before:None,
                        sats: f.2,
                        confirmations: 10,
                        txid: format!("{:064x}", k * 10 + e as usize),
                        vout: 0,
                        time: None,
                    })
                    .collect(),
            });
        }
    }
    GridRead {
        refuges: names.iter().map(|n| (*n).to_owned()).collect(),
        wallets,
        epochs: EpochValues {
            blocks: tip as u64,
            mediantime: 1_893_456_000,
            d: vec![FirstEpoch::Epoch(1); names.len()],
            o: vec![FirstEpoch::Epoch(1); names.len()],
            limit: vec![],
            time_axis: vec![],
        },
        set_id: "52f7710efc8c50c5".to_owned(),
        complete: true,
        roles_known: true,
    }
}

fn sample_plate_kits(app: &AppWindow) {
    use mr_gui::ui::{CrKit, CrTile, CreateBridge, RestoreBridge};
    let create = app.global::<CreateBridge>();
    let restore = app.global::<RestoreBridge>();
    let set_id = "52f7710efc8c50c5";
    create.set_set_id(set_id.into());
    restore.set_set_id(set_id.into());
    restore.set_s5_text("The entered plates belong to this Refugium.".into());
    restore.set_key_entry_count(2);
    create.set_plates_total("6 plates across 2 kits".into());
    let kits = ["Creator’s kit", "Recovery kit"].map(|title| CrKit {
        title: title.into(),
        count_line: "1 Refugium card · 1 seed plate · 1 key plate".into(),
        tiles: slint::ModelRc::new(slint::VecModel::from(vec![
            CrTile {
                kind: 0,
                label: "Refugium card".into(),
                mark: "MR1".into(),
            },
            CrTile {
                kind: 1,
                label: "Seed plate".into(),
                mark: "Seed A".into(),
            },
            CrTile {
                kind: 2,
                label: "Key plate".into(),
                mark: "MK1".into(),
            },
        ])),
        ..Default::default()
    });
    create.set_kit_cards(slint::ModelRc::new(slint::VecModel::from(Vec::from(kits))));
}

fn sample_engraving(app: &AppWindow) {
    use mr_gui::ui::{CrEngraveGroup, CrEngraveRow, CrPayload, CrSeedRow, CreateBridge};
    use slint::Model;
    let create = app.global::<CreateBridge>();
    create.set_bmo(false);
    create.set_step(6);
    let rail: Vec<_> = create
        .get_rail()
        .iter()
        .map(|mut row| {
            row.current = row.number == 6;
            row.open = row.number <= 6;
            row.status = i32::from(row.number < 6);
            row.reason = "".into();
            row
        })
        .collect();
    create.set_rail(slint::ModelRc::new(slint::VecModel::from(rail)));
    create.set_steps_reason("".into());
    create.set_kicker("Create a Refugium · Step 6 of 9".into());
    create.set_bar_primary_label("Continue to Closing sitting".into());
    create.set_bar_reason("Finish the engraving checklist first.".into());
    create.set_bar_back_label("Back to Plate plan".into());
    create.set_engrave_payloads(slint::ModelRc::new(slint::VecModel::from(vec![
        CrPayload {
            counts: "2 kits · 4 public cards".into(),
            digest_label: "Payload digest".into(),
            digest: "Illustrative digest".into(),
            button_label: "Save the kit payload plan…".into(),
            ..Default::default()
        },
    ])));

    create.set_page_title("Engrave the plates".into());
    create.set_page_intro("Work through each kit with the physical plates in front of you.".into());
    create.set_engrave_seed_rows(slint::ModelRc::new(slint::VecModel::from(vec![
        CrSeedRow {
            title: "Creator’s seed plate".into(),
            mark: "Seed A".into(),
            ticked: true,
            ..Default::default()
        },
    ])));
    let groups = ["Creator’s kit", "Recovery kit"].map(|title| CrEngraveGroup {
        title: title.into(),
        rows: slint::ModelRc::new(slint::VecModel::from(vec![CrEngraveRow {
            title: "Refugium card".into(),
            kind: "MR1".into(),
            mark: "0011aabb".into(),
            ..Default::default()
        }])),
        ..Default::default()
    });
    create.set_engrave_groups(slint::ModelRc::new(slint::VecModel::from(Vec::from(
        groups,
    ))));
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    mr_gui::grid_round::set_settings_dir(None);
    let window = screenshot::headless_window()?;
    let app = AppWindow::new()?;
    let session = shell::install_round(
        &app,
        refugium_view::fixtures::profiles(),
        screenshot::no_node(),
        Rc::new(mr_gui::clock::InstantClock::new()),
    );
    let mut args = std::env::args().skip(1);
    let dst = args.next().ok_or("output directory required")?;
    let mode = args.next().ok_or("design required")?;
    let palette = args.next().ok_or("theme required")?;
    let theme = app.global::<Theme>();
    if !theme.get_designs().iter().any(|d| d.name == mode.as_str())
        || !theme
            .get_palettes()
            .iter()
            .any(|p| p.name == palette.as_str())
    {
        return Err("unknown design or theme".into());
    }
    std::fs::create_dir_all(&dst)?;
    app.global::<HelpBridge>().set_explainer_open(false);
    let shell = app.global::<ShellBridge>();
    theme.invoke_choose_view(mode.as_str().into());
    theme.invoke_choose_palette(palette.as_str().into());
    app.show()?;
    let save = |name: &str| -> std::io::Result<()> {
        let frame = screenshot::capture(&window, (1440, 1000), 1.0);
        screenshot::write_png(&frame, &Path::new(&dst).join(format!("{name}.png")))
    };
    save("start")?;
    shell.invoke_navigate(Route::CreateSetup);
    app.global::<mr_gui::ui::OverviewBridge>().set_open(false);
    save("create")?;
    sample_engraving(&app);
    save("engrave")?;
    shell.set_route(Route::Dashboard);
    let balance = app.global::<BalanceBridge>();
    balance.set_balance_title("Family Refugium".into());
    balance.set_has_sums(true);
    balance.set_total_line("Total in this Refugium: 0.85000000 sBTC".into());
    balance.set_total_head("Total in this Refugium".into());
    balance.set_total_figure("0.85000000 sBTC".into());
    balance.set_total_tail("".into());
    app.global::<mr_gui::ui::NodeBridge>().set_synced(true);
    balance.set_enter_label("".into());
    balance.set_read_line("Illustrative signet read".into());
    balance.set_header_receive_needs("".into());
    let mut read = multi_read(
        &["Family reserve", "Continuity"],
        &[(0, 1, 60_000_000), (1, 1, 25_000_000)],
    );
    for wallet in &mut read.wallets {
        if wallet.k == 1 {
            wallet.label = wallet.label.replace(
                "@1 from height",
                "@1 each UTXO's confirmation + 52,560 blocks; @1 from height",
            );
        }
    }
    if mode != "Map" || palette == "Paper" {
        use refugium_view::balance::FirstEpoch;
        use refugium_view::dashboard::grid::date_unix;
        read.epochs.mediantime = u64::try_from(
            date_unix("2026-12-15").ok_or("invalid gallery date")?
                - if mode == "Cards" || mode == "Guided" {
                    144 * 600
                } else {
                    39_420 * 600
                },
        )?;
        read.epochs.d.fill(FirstEpoch::Epoch(2));
        for wallet in &mut read.wallets {
            if wallet.e == 0 {
                wallet.e = 3;
            }
            let paths = if wallet.k == 0 {
                format!("@1 from {}-12-15", 2025 + wallet.e)
            } else {
                "@1 each UTXO's confirmation + 52,560 blocks".to_owned()
            };
            wallet.label = format!(
                "member ({}, 0) [card 0011aabb]: chain 0, change chain 1; @0 any time; {paths}; shape {} (id 0102030{})",
                wallet.e, wallet.k, wallet.k
            );
            for coin in &mut wallet.coins {
                coin.confirmations = 13_141;
            }
        }
    }
    mr_gui::grid_round::show(&app, Some(&read));
    let grid = app.global::<GridBridge>();
    assert!(grid.get_shown());
    save("dashboard")?;
    if mode == "Cards" || mode == "Guided" {
        let size = if mode == "Cards" {
            (1380, 845)
        } else {
            (1200, 748)
        };
        for (name, size) in [("reference", size), ("narrow", (600, 850))] {
            screenshot::write_png(
                &screenshot::capture(&window, size, 1.),
                &Path::new(&dst).join(format!("{name}.png")),
            )?;
        }
    }
    if mode == "Register" {
        for (name, size) in [
            ("register-reference", (1200, 748)),
            ("register-narrow", (600, 850)),
        ] {
            screenshot::write_png(
                &screenshot::capture(&window, size, 1.),
                &Path::new(&dst).join(format!("{name}.png")),
            )?;
        }
    }
    if mode == "Map" && palette == "Paper" {
        for (name, size) in [("map-reference", (1200, 748)), ("map-narrow", (480, 800))] {
            screenshot::write_png(
                &screenshot::capture(&window, size, 1.),
                &Path::new(&dst).join(format!("{name}.png")),
            )?;
        }
        let mut many = read.clone();
        many.refuges[0] = "Family reserve for children and grandchildren".into();
        many.epochs
            .d
            .fill(refugium_view::balance::FirstEpoch::Epoch(11));
        let templates: Vec<_> = read.wallets.iter().filter(|wallet| wallet.e == 3).collect();
        for e in 4..=12 {
            for template in &templates {
                let mut wallet = (*template).clone();
                wallet.e = e;
                wallet.label = wallet
                    .label
                    .replace("member (3, 0)", &format!("member ({e}, 0)"))
                    .replace("2028-12-15", &format!("{}-12-15", 2025 + e));
                many.wallets.push(wallet);
            }
        }
        mr_gui::grid_round::show(&app, Some(&many));
        screenshot::write_png(
            &screenshot::capture(&window, (600, 850), 1.),
            &Path::new(&dst).join("map-many-epochs.png"),
        )?;
        mr_gui::grid_round::show(&app, Some(&read));
    }
    shell.set_route(Route::Wallet);
    shell.set_wallet_body(true);
    shell.set_wallet_k(0);
    shell.set_wallet_e(1);
    shell.set_wallet_heading("Family reserve · Epoch I".into());
    shell.set_wallet_total("0.60000000 sBTC".into());
    shell.set_wallet_visual(true);
    shell.set_wallet_numeral("I".into());
    shell.set_wallet_tile_caption("15 December 2030".into());
    shell.set_wallet_subtitle_full("Opens by date".into());
    use mr_gui::ui::{WalletActivity, WalletControl, WalletWho};
    let model = |controls: Vec<WalletControl>| slint::ModelRc::new(slint::VecModel::from(controls));
    let controls: Vec<_> = ["Receive", "Send", "Refresh the wait", "Move forward"]
        .into_iter()
        .enumerate()
        .map(|(i, label)| WalletControl {
            idx: i as i32,
            label: label.into(),
            enabled: i != 2,
            line: if i == 2 {
                "This wallet opens by date."
            } else {
                ""
            }
            .into(),
            ..Default::default()
        })
        .collect();
    shell.set_wallet_action_controls(model(controls[2..].to_vec()));
    shell.set_wallet_controls(model(controls));
    shell.set_wallet_who(slint::ModelRc::new(slint::VecModel::from(vec![
        WalletWho {
            who: "Owner".into(),
            when: "Any time".into(),
        },
        WalletWho {
            who: "Heir".into(),
            when: "From 15 December 2030".into(),
        },
    ])));
    shell.set_wallet_activity_heading("Activity".into());
    shell.set_wallet_activity(slint::ModelRc::new(slint::VecModel::from(vec![
        WalletActivity {
            what: "Deposit".into(),
            when: "10 confirmations".into(),
            received: true,
            amount: "0.60000000 sBTC".into(),
            opens: "15 December 2030".into(),
            ..Default::default()
        },
    ])));
    save("wallet")?;

    shell.set_route(Route::RoundMoveForward);
    let a = app.global::<mr_gui::ui::ActionBridge>();
    a.set_title("Move forward".into());
    a.set_lead("Move all confirmed coins from Family reserve, Epoch I to Epoch II.".into());
    a.set_has_view(true);
    a.set_has_picture(true);
    a.set_pic_before_head("Before, in Epoch I".into());
    a.set_pic_before(mr_gui::ui::PicTile {
        big: "I".into(),
        ..Default::default()
    });
    a.set_pic_before_caption("Calendar date · 2030-12-15".into());
    a.set_pic_after_head("After, in Epoch II".into());
    a.set_pic_after(mr_gui::ui::PicTile {
        big: "II".into(),
        ..Default::default()
    });
    a.set_pic_after_caption("Calendar date · 2031-12-15".into());
    a.set_pic_into_refuge("Family reserve".into());
    a.set_pic_into_epoch("Epoch II".into());
    a.set_pic_into_amount("0.60000000 sBTC".into());
    a.set_transfer_inputs("0.60000000 sBTC".into());
    a.set_transfer_output("0.59999600 sBTC (estimated)".into());
    a.set_fee("2".into());
    save("move-forward")?;
    for (route, title) in [
        (Route::RoundRefresh, "Refresh the wait"),
        (Route::RoundMoveIn, "Move into this wallet"),
    ] {
        shell.set_route(route);
        a.set_title(title.into());
        a.set_lead(
            if route == Route::RoundRefresh {
                "Send the confirmed coins back to this wallet to restart their wait."
            } else {
                "Move confirmed coins from the variant into the main wallet at this epoch."
            }
            .into(),
        );
        a.set_has_picture(route == Route::RoundRefresh);
        if route == Route::RoundRefresh {
            a.set_pic_before_head("Current wait".into());
            a.set_pic_after_head("After confirmation".into());
            a.set_pic_before(mr_gui::ui::PicTile {
                ring: true,
                big: "6".into(),
                small: "of 12 months".into(),
                left: "left".into(),
                ..Default::default()
            });
            a.set_pic_after(mr_gui::ui::PicTile {
                ring: true,
                arc_full: true,
                big: "12".into(),
                small: "of 12 months".into(),
                left: "left".into(),
                ..Default::default()
            });
            a.set_pic_before_caption("Existing deposit".into());
            a.set_pic_after_caption("New deposit in the same wallet".into());
        }
        a.set_has_view(true);
        a.set_box_heading(refugium_view::action::BOX_HEADING.into());
        a.set_box_lines(slint::ModelRc::new(slint::VecModel::from(vec![
            refugium_view::action::BOX_LINE_1.into(),
            refugium_view::action::BOX_LINE_3.into(),
        ])));
        save(if route == Route::RoundRefresh {
            "refresh"
        } else {
            "move-in"
        })?;
    }
    for (route, name) in [
        (Route::Node, "node"),
        (Route::Restore, "restore"),
        (Route::RoundSend, "send"),
        (Route::RailPlates, "plates"),
        (Route::RailSigners, "signers"),
        (Route::RailSettings, "settings"),
        (Route::RailKits, "kits"),
        (Route::Tour, "tour"),
        (Route::FindingYourWay, "finding-your-way"),
        (Route::ManualPage, "manual"),
        (Route::GlossaryPage, "glossary"),
        (Route::OpenFromPlates, "open-from-plates"),
        (Route::ReportCompromise, "report-compromise"),
        (Route::Overview, "overview"),
        (Route::Setups, "setups"),
        (Route::PlatesKits, "plates-kits"),
        (Route::Signers, "profile-signers"),
        (Route::RecoveryManual, "recovery-manual"),
        (Route::Receive, "receive"),
        (Route::Epochs, "epochs"),
        (Route::CreateWizard, "create-wizard"),
    ] {
        if shell::from_ui(route).needs_profile() && session.view.borrow().active_profile().is_none()
        {
            app.invoke_open_profile(0);
        }
        shell.invoke_navigate(route);
        assert_eq!(shell.get_route(), route);
        if route == Route::RailPlates {
            sample_plate_kits(&app);
        }
        save(name)?;
    }
    app.hide()?;
    for shot in screenshot::SHOTS
        .iter()
        .chain(mr_gui::dashboard::SHOTS)
        .chain(mr_gui::wizard::SHOTS)
    {
        let app = AppWindow::new()?;
        let view = shell::install(
            &app,
            refugium_view::fixtures::profiles(),
            screenshot::no_node(),
            Rc::new(mr_gui::clock::InstantClock::new()),
        );
        (shot.set)(&view, &app);
        let theme = app.global::<Theme>();
        theme.invoke_choose_view(mode.as_str().into());
        theme.invoke_choose_palette(palette.as_str().into());
        app.show()?;
        screenshot::write_png(
            &screenshot::capture(&window, shot.size, 1.0),
            &Path::new(&dst).join(format!("{}.png", shot.name)),
        )?;
        app.hide()?;
    }
    Ok(())
}
