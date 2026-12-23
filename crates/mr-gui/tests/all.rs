//! One integration-test binary for mr-gui (`gui_tests`): every file that was its own
//! test binary is a module here, so the test build links once, not once per file.
mod accessibility;
mod atspi_state;
mod balance_behaviour;
mod behaviour;
mod clipboard_clear;
mod common;
// Shared by three modules: loaded once here (a file may be loaded as a module only once).
mod contrast;
mod core_dumps;
mod create_6_9_behaviour;
mod create_6_9_help;
mod create_menu_behaviour;
mod create_menu_survivors;
mod create_round_behaviour;
mod dashboard_accessibility;
mod dashboard_behaviour;
mod dashboard_contrast;
mod design_rules;
mod dialog_enter;
mod exit_codes;
#[allow(dead_code)]
#[path = "../../refugium-view/tests/support/family.rs"]
mod family;
mod field_length;
mod fonts;
mod grid_behaviour;
mod intro_3panel;
mod keyboard;
mod kits_page;
#[path = "../../refugium-view/tests/support/kits.rs"]
mod kits_support;
mod launcher;
mod launcher_windows;
#[path = "../../refugium-view/tests/support/menu_records.rs"]
mod menu_records;
mod message_keys;
mod message_pdeathsig;
mod modifiers;
mod moh_gui;
mod moh_gui_restore;
mod monkey;
mod motion;
mod node_screen;
mod page_keys;
mod page_keys_create;
mod popup_callout;
mod restore_behaviour;
mod round_fields;
mod round_screens;
mod save_load_behaviour;
mod scp_create_finish;
mod screens_plan_behaviour;
mod screenshots;
mod scroll;
mod selectable_drag;
mod selection_paste;
mod send_behaviour;
mod start_arrows;
mod start_cards;
mod state_colour;
mod theme_tokens;
mod variants_move_in_behaviour;
mod version;
mod w2_cross_repo_sitting;
mod w2_receive_warns_screen;
mod w2_sitting_behaviour;
mod w2_sitting_wiring;
mod w38_xvfb;
mod wedge_seed;
mod wizard_accessibility;
mod wizard_behaviour;
mod wizard_contrast;
mod wizard_keyboard;
mod worker;
mod xvfb;
mod yours_host;
