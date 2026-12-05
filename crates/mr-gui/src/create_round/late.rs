//! Create steps 6 and 7 (the Create 6-9 spec C9-4, C9-5): what the screens show of the
//! engrave list, mr's closing checklist and the plate spot-check. Every rule and text is the
//! model's (`refugium_view::create::late`); this module draws it.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use refugium_view::create::late::{RangeState, WholeState};
use refugium_view::create::{self, CreateModel};
use refugium_view::wizard::texts::fill;
use slint::{ModelRc, VecModel};

use crate::ui::{
    CrClosingRow, CrEngraveGroup, CrEngraveRow, CrPayload, CrRegRefuge, CrRegSeat, CrSeedRow,
    CrSpotRange, CrSpotRow, CreateBridge,
};

fn model<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}

/// The texts set once.
pub(super) fn set_texts(b: &CreateBridge) {
    b.set_engrave_md1_label(create::MD1_SWITCH.into());
    b.set_engrave_md1_hint(create::MD1_HINT.into());
    b.set_engrave_part1_heading(create::PART1_HEADING.into());
    b.set_engrave_part1_lead(create::PART1_LEAD.into());
    b.set_engrave_part2_heading(create::PART2_HEADING.into());
    b.set_engrave_part3_heading(create::PART3_HEADING.into());
    b.set_engrave_part4_heading(create::PART4_HEADING.into());
    b.set_engrave_part4_lead(create::PART4_LEAD.into());
    b.set_engrave_end_wiped(create::END_WIPED.into());
    b.set_engrave_end_failed(create::END_FAILED.into());
    b.set_label_optional(create::LABEL_OPTIONAL.into());
    b.set_closing_list_heading(create::CLOSING_LIST_HEADING.into());
    b.set_closing_done_label(create::CLOSING_DONE.into());
    b.set_spot_heading(create::SPOT_HEADING.into());
    b.set_spot_lead(create::SPOT_LEAD.into());
}

/// Draw step 6's list and step 7's rows and blocks.
pub(super) fn draw(b: &CreateBridge, m: &CreateModel) {
    b.set_backup_progress(super::strings_of(m.backup_progress()));
    b.set_backups_complete(m.backups_complete());
    let (groups, refusal) = match m.engrave_list() {
        Some(Ok(g)) => (g, String::new()),
        Some(Err(e)) => (Vec::new(), e),
        None => (Vec::new(), String::new()),
    };
    b.set_engrave_refusal(refusal.into());
    let groups: Vec<CrEngraveGroup> = groups
        .into_iter()
        .map(|g| CrEngraveGroup {
            complete: g
                .kit
                .and_then(|kit| m.kit_complete(kit))
                .unwrap_or_default()
                .into(),
            title: g.title.into(),
            rows: model(
                g.rows
                    .into_iter()
                    .map(|r| CrEngraveRow {
                        kit: i32::try_from(r.kit).unwrap_or(0),
                        tick_name: r.tick_name().into(),
                        ticked: m.row_ticked(&r),
                        string: r.string.into(),
                        title: r.title.into(),
                        mark: r.mark.into(),
                        label: r.label,
                        kind: r.kind_word.to_uppercase().into(),
                        handshake: r.handshake.into(),
                    })
                    .collect(),
            ),
        })
        .collect();
    b.set_engrave_groups(model(groups));
    b.set_engrave_seed_rows(model(
        m.seed_rows()
            .into_iter()
            .map(|r| CrSeedRow {
                kit: r.kit.and_then(|k| i32::try_from(k).ok()).unwrap_or(-1),
                name: r.name.into(),
                mark: r.mark.into(),
                title: r.title.into(),
                hint: r.hint.into(),
                tick_name: r.tick_name.into(),
                ticked: r.ticked,
            })
            .collect(),
    ));
    b.set_engrave_payloads(model(
        m.payloads()
            .into_iter()
            .map(|p| CrPayload {
                x: i32::try_from(p.x).unwrap_or(1),
                counts: p.counts.into(),
                digest_label: create::PAYLOAD_DIGEST_LABEL.into(),
                digest: p.digest.into(),
                refusal: p.refusal.unwrap_or_default().into(),
                button_label: create::SAVE_PLAN.into(),
                saved_line: p.saved.unwrap_or_default().into(),
            })
            .collect(),
    ));
    b.set_engrave_compare_hint(
        if m.payloads().is_empty() {
            ""
        } else {
            create::COMPARE_HINT
        }
        .into(),
    );
    b.set_engrave_payloads_refusal(m.payload_refusal().unwrap_or_default().into());
    let switch = m.md1_switch();
    b.set_engrave_md1_shown(switch.is_some());
    b.set_engrave_md1_on(switch.as_ref().is_some_and(|s| s.on));
    b.set_engrave_md1_enabled(switch.as_ref().is_some_and(|s| s.enabled));
    b.set_engrave_md1_reason(switch.and_then(|s| s.reason).unwrap_or_default().into());
    b.set_engrave_resume(m.resume_line().unwrap_or_default().into());
    b.set_engrave_end(match m.end_choice() {
        None => 0,
        Some(create::late::EndChoice::Wiped) => 1,
        Some(create::late::EndChoice::Failed) => 2,
    });
    let (rows, note) = m.closing_checklist();
    b.set_closing_rows(model(
        rows.into_iter()
            .map(|r| CrClosingRow {
                display: r.display.into(),
                line: r.line.into(),
                ticked: r.ticked,
                tick_name: r.tick_name.into(),
                role_table: r.role_table.join("\n").into(),
                note: r.note.into(),
            })
            .collect(),
    ));
    b.set_closing_signer_note(if note { create::SIGNER_LINE_NOTE } else { "" }.into());
    let spots: Vec<CrSpotRow> = m
        .spot_rows()
        .into_iter()
        .map(|s| {
            let ranges: Vec<CrSpotRange> = s
                .ranges
                .iter()
                .map(|r| CrSpotRange {
                    label: r.label.clone().into(),
                    typed: r.typed.clone().into(),
                    state: match r.state {
                        RangeState::Open => 0,
                        RangeState::Matched => 1,
                        RangeState::Differs => 2,
                        RangeState::DiffersTwice => 3,
                    },
                    message: match r.state {
                        RangeState::Open => "",
                        RangeState::Matched => create::SPOT_MATCH,
                        RangeState::Differs => create::SPOT_DIFFERS,
                        RangeState::DiffersTwice => create::SPOT_DIFFERS_TWICE,
                    }
                    .into(),
                })
                .collect();
            let whole_message = match s.whole {
                WholeState::Differs(n) => fill(
                    create::SPOT_MANY_CHARS,
                    &[("<N>", &n.to_string()), ("<plate title>", &s.title)],
                ),
                _ => String::new(),
            };
            CrSpotRow {
                kit: i32::try_from(s.kit).unwrap_or(0),
                string: s.string.into(),
                title: s.title.into(),
                ranges: model(ranges),
                whole_shown: s.whole_label.is_some(),
                whole_label: s.whole_label.unwrap_or_default().into(),
                whole_typed: s.whole_typed.into(),
                whole_message: whole_message.into(),
                matched: s.whole == WholeState::Matched,
                matched_text: create::SPOT_MATCH.into(),
                misengraved: s.misengraved.unwrap_or_default().into(),
            }
        })
        .collect();
    b.set_spot_rows(model(spots));
}

// ---- step 8 ------------------------------------------------------------------------------

/// Draw step 8's page and the live note of the read-only steps (C9-6).
pub(super) fn draw_register(b: &CreateBridge, m: &CreateModel) {
    b.set_live_note(m.live_note(m.current_step()).unwrap_or_default().into());
    let Some(v) = m.register_view() else {
        b.set_register_wallet_line("".into());
        return;
    };
    b.set_register_answer(v.answer.unwrap_or_default().into());
    b.set_register_wallet_line(v.wallet_line.into());
    b.set_register_file_label(v.file_label.into());
    b.set_register_file_enabled(v.file_enabled);
    b.set_register_file_reason(v.file_reason.unwrap_or_default().into());
    b.set_register_saved_line(v.saved_line.unwrap_or_default().into());
    b.set_register_refuges(model(
        v.refuges
            .into_iter()
            .map(|r| CrRegRefuge {
                name: r.name.into(),
                chosen: r.chosen,
                enabled: r.enabled,
            })
            .collect(),
    ));
    b.set_register_seats(model(
        v.seats
            .into_iter()
            .map(|s| CrRegSeat {
                registered_spoken: format!("{}, {}", s.name, s.registered_label).into(),
                refused_spoken: format!("{}, {}", s.name, s.refused_label).into(),
                name: s.name.into(),
                held_by: s.held_by.into(),
                registered: s.registered,
                refused: s.refused,
                refused_text: s.refused_text.unwrap_or_default().into(),
            })
            .collect(),
    ));
    b.set_register_seats_line(v.seats_line.unwrap_or_default().into());
    b.set_register_twice_note(v.twice_note.unwrap_or_default().into());
    b.set_register_offline_shown(v.offline_tick.is_some());
    b.set_register_offline_label(create::OFFLINE_COPY_TICK.into());
    b.set_register_offline_ticked(v.offline_tick.is_some_and(|t| t.ticked));
    b.set_register_tip_fields(v.tip_fields);
    b.set_register_tip_height_label(v.tip_height_label.into());
    b.set_register_tip_time_label(v.tip_time_label.into());
    b.set_register_tip_button(v.tip_button.into());
    b.set_register_tip_height(v.tip_height.into());
    b.set_register_tip_time(v.tip_time.into());
    b.set_register_tip_refused(v.tip_refused.unwrap_or_default().into());
    b.set_register_typed_answer(v.typed_answer.unwrap_or_default().into());
}

/// Draw step 9's page (C9-7).
pub(super) fn draw_first(b: &CreateBridge, m: &CreateModel, node: &refugium_node::node::Node) {
    let Some(v) = m.first_address_view(node) else {
        return;
    };
    let strings = |v: Vec<String>| {
        model(
            v.into_iter()
                .map(slint::SharedString::from)
                .collect::<Vec<_>>(),
        )
    };
    b.set_first_button_label(v.button_label.into());
    b.set_first_button_enabled(v.button_enabled);
    b.set_first_button_reason(v.button_reason.unwrap_or_default().into());
    b.set_first_address(v.address.unwrap_or_default().into());
    b.set_first_under(v.under_address.unwrap_or_default().into());
    b.set_first_tick_shown(v.tick_shown);
    b.set_first_tick_label(v.tick_label.into());
    b.set_first_ticked(v.ticked);
    b.set_first_copy_enabled(v.copy_enabled);
    b.set_first_copy_reason(v.copy_reason.unwrap_or_default().into());
    b.set_first_too_close(v.too_close.unwrap_or_default().into());
    b.set_first_lines(strings(v.lines));
    b.set_first_panel(strings(v.panel));
}
