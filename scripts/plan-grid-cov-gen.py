#!/usr/bin/env python3
"""plan-grid-cov-gen.py: writes the plan's coverage map from the spec and the unit -> rows table below.

Usage: plan-grid-cov-gen.py SPEC > COV      (SPEC the grid spec; no docs path is written here)
One line per sentence of every unit (scripts/plan-grid-units.py): spec line, section, quote (the sentence's first
12 words), rows. A unit's rows are the table's; OVERRIDE keys `unit#i` (sentence i, 0-based) or `unit#i-` (sentence i
onwards) replace them. A unit missing from the table is an error. Edit this table, regenerate, run the gate.
"""
import importlib.util, os, re, sys

here = os.path.dirname(os.path.abspath(__file__))
spec_ = importlib.util.spec_from_file_location("units", os.path.join(here, "plan-grid-units.py"))
U = importlib.util.module_from_spec(spec_)
spec_.loader.exec_module(U)

V = "grp_gr18_texts_verbatim"
R = {
 # GR-2
 "GR-2.b1": "grp_cell_amount_and_state, grid_variant_coins_lead_the_cell",
 "GR-2.b2": "grid_coin_opening_oldest, grp_first_coins_left_soon_due, grid_wait_cell_floor, grid_cell_both_dates, grp_regtest_coin_opening_oldest",
 "GR-2.b3": "grp_first_coins_left_soon_due, grid_variant_coins_lead_the_cell",
 "GR-2.b4": "grp_first_coins_left_soon_due",
 "GR-2.b5": "grp_first_coins_left_soon_due, grid_ring_follows_date_path",
 "GR-2.b6": "grp_time_lock_and_no_lock_detection, grid_calendar_cell_reading_line",
 "GR-2.b7": "grp_time_lock_and_no_lock_detection, grid_no_opening_cell",
 "GR-2.b8": "grp_calendar_cell_hp, grid_calendar_date_placement_future, grid_calendar_date_placement_past",
 "GR-2.b9": "grid_window_starts_at_oldest_funded_epoch",
 "GR-2.b10": "grid_sorts_and_ties",
 # GR-3
 "GR-3.1": "grp_panel_replaces_stub",
 "GR-3.2": "grp_axis_and_heading_texts, grid_no_funded_cell_subtitle, grp_panel_replaces_stub, grp_earlier_button_on_screen",
 "GR-3.3": "grid_window_starts_at_oldest_funded_epoch, grid_no_funded_cell_subtitle, grid_calendar_date_placement_past, grp_earlier_button_on_screen",
 "GR-3.4": "grid_scale_per_shortest_delta, grid_tick_labels_thin, grid_scale_counts_time_lock_delta, grid_tick_every_52560_blocks, grp_time_line_on_screen",
 "GR-3.4.s1": "grid_scale_per_shortest_delta",
 "GR-3.4.s2": "grid_scale_per_shortest_delta, grid_tick_labels_thin",
 "GR-3.4.s3": "grid_scale_per_shortest_delta",
 "GR-3.5": "grp_axis_and_heading_texts, grp_time_line_on_screen, grp_label_card",
 "GR-3.6": "grid_rows_draw_to_one_epoch_past, grp_cell_placement_and_leaders",
 "GR-3.7": "grid_more_marker_looks",
 "GR-3.8": "grp_panel_replaces_stub, grp_cell_faces",
 # GR-4
 "GR-4.1": "grp_label_card",
 "GR-4.2": "grid_rail_is_label_top_edge",
 "GR-4.3": "grp_label_card, grid_rule_line_texts, grid_refused_row, grid_no_opening_cell",
 "GR-4.3.s1": "grp_label_card", "GR-4.3.s2": "grp_label_card", "GR-4.3.s3": "grp_label_card",
 "GR-4.4": "grp_label_card, grp_a11y_names, grp_drag_ghost_and_drop_line",
 # GR-5
 "GR-5.1": "grp_cell_placement_and_leaders, grid_empty_cell_ideal_x, grid_calendar_date_placement_future, grid_window_shows_due_wait_cell, grid_no_opening_cell",
 "GR-5.2": "grp_cell_faces",
 "GR-5.2.s1": "grp_cell_faces",
 "GR-5.2.s2": "grid_cell_short_reading_lines, grid_calendar_cell_reading_line, grid_wait_cell_calendar_line, grid_cell_both_dates, grid_wait_cell_floor, grid_calendar_cell_past_date, grp_cell_faces",
 "GR-5.2.s3": "grp_cell_faces",
 "GR-5.2.s4": "grp_cell_faces, grp_amount_fit",
 "GR-5.2.s5": "grp_tag_table, grp_cell_faces",
 "GR-5.3": "grp_cell_faces, grid_cell_opens_wallet, grid_hover_card_selected_look_eases_on_pointer",
 "GR-5.4": "grp_tag_table, grid_cell_tags_by_first_coins",
 "GR-5.4.s1": "grp_tag_table, grid_floored_wait_open_epoch_not_open_to_heir", "GR-5.4.s2": "grp_tag_table", "GR-5.4.s3": "grp_tag_table, grid_cell_tags_by_first_coins, grid_due_hover_by_target",
 "GR-5.4.s4": "grp_tag_table", "GR-5.4.s5": "grp_tag_table",
 "GR-5.4.s6": "grp_tag_table, grid_calendar_cell_tags_by_kind, grid_no_opening_cell, grid_refused_row, grid_seconds_wait_cell_has_no_state, grid_o_refused_no_open_claim",
 "GR-5.5": "grp_rail_marks, grid_empty_cell_ideal_x",
 # GR-6
 "GR-6.b1": "grid_ring_drains_from_twelve, grp_ring_cases, grp_cell_faces",
 "GR-6.b2": "grp_ring_cases, grid_ring_follows_date_path",
 "GR-6.b3": "grp_ring_cases, grid_empty_cell_ideal_x",
 "GR-6.b4": "grp_ring_cases, grid_ring_follows_date_path",
 "GR-6.b5": "grp_cell_faces",
 # GR-7
 "GR-7.b1": "grid_cell_short_reading_lines, grid_rule_line_texts, grp_key_lines",
 # GR-8
 "GR-8.1": "grid_hover_card_opens_on_focus_and_esc_closes, grid_hover_latest_event_wins, grp_hover_card_look_and_stays",
 "GR-8.2": "grp_hover_card_look_and_stays, grid_hover_card_above_in_last_row",
 "GR-8.3": "NOT:the definitions build (with the glossary pass and Settings; GR-26)",
 "GR-8.4": "grid_hover_card_texts",
 "GR-8.4.s1": "grid_calendar_cell_tags_by_kind, grid_calendar_cell_reading_line",
 "GR-8.4.s2": "grid_no_opening_cell, grid_seconds_wait_cell_has_no_state",
 "GR-8.4.s3": "grid_wait_cell_floor, grid_wait_cell_calendar_line, grid_hover_card_texts",
 "GR-8.4.s4": "grid_hover_card_texts",
 "GR-8.4.s5": "grid_cell_short_reading_lines, grid_wait_cell_floor, grid_wait_cell_calendar_line, grid_cell_both_dates, grid_hover_card_texts",
 "GR-8.4.s6": "grid_hover_card_texts",
 "GR-8.4.s7": "grid_hover_card_texts, grid_cell_tags_by_first_coins, grid_floored_wait_open_epoch_not_open_to_heir, grid_floored_due_coin_hover_has_no_open_at_once",
 "GR-8.4.s8": "grid_due_hover_by_target",
 "GR-8.4.s9": "grid_refused_row, grid_variant_coins_lead_the_cell",
 "GR-8.4.s9#1-": "grid_variant_coins_lead_the_cell, grid_hover_card_texts",
 # GR-9
 "GR-9.1": "grid_sorts_and_ties, grid_sort_calendar_refuge_by_placement",
 "GR-9.2": "grp_order_button_and_menu_look",
 "GR-9.3": "grid_order_menu_items, grp_order_button_and_menu_look",
 "GR-9.4": "grp_handle_strip_and_disabled",
 "GR-9.5": "grid_arrows_focus_and_ends",
 "GR-9.6": "grid_drag_esc_puts_back, grp_drag_ghost_and_drop_line",
 "GR-9.7": "grid_move_switches_to_your_order, grp_drag_ghost_and_drop_line",
 "GR-9.8": "grid_order_remembered_hashed, grid_new_refuge_joins_end, grp_settings_file_robustness",
 "GR-9.9": "grid_one_refuge_no_order_controls",
 # GR-10
 "GR-10.1": "grid_tab_order, grp_banner_on_screen",
 "GR-10.2": "grid_shift_f10_opens_menu, grid_order_menu_up_down, grid_left_right_move_focus_in_row, grid_up_down_move_between_rows, grid_hover_card_opens_on_focus_and_esc_closes, grp_paging_keys_page_the_page",
 "GR-10.3": "grid_crumb_row_focus, grid_sticky_column_scrolls_sideways, grid_left_right_move_focus_in_row",
 "GR-10.4": "grid_keyboard_changes_instant",
 "GR-10.5": "grp_focus_after_read, grid_read_ends_during_drag, grid_one_refuge_no_order_controls, grp_banner_on_screen",
 "GR-10.6": "grid_esc_from_wallet_focuses_its_cell",
 # GR-11
 "GR-11.b1": "grp_panel_replaces_stub",
 "GR-11.b2": "grp_a11y_names, grid_cell_tags_by_first_coins",
 "GR-11.b3": "grp_cell_faces, grid_variant_marks_geometry",
 "GR-11.b4": "grp_label_card, grp_a11y_names, grp_handle_strip_and_disabled",
 "GR-11.b5": "grid_move_announcement",
 "GR-11.b6": "grid_more_marker_looks, grp_a11y_names",
 "GR-11.b7": "grp_order_button_and_menu_look",
 "GR-11.b8": "grp_banner_on_screen",
 # GR-12
 "GR-12.1": "grid_banner_arrived_coin, grid_calendar_cell_tags_by_kind, grid_banner_variant_only, grid_banner_both_stacked, grp_banner_on_screen, grid_banner_coin_own_opening, grid_o_refused_no_open_claim, grid_banner_arrival_boundaries, grid_banner_unconfirmed_needs_height_reached",
 "GR-12.2": "grp_banner_on_screen, grp_banner_texts_and_set, grid_banner_open_button, grid_banner_variant_only, grid_banner_variant_only_several, grid_banner_both_stacked, grid_banner_confirmed_over_own_coins",
 "GR-12.3": "grid_banner_dismiss_until_new_coin, grid_banner_dismiss_each, grp_banner_texts_and_set",
 "GR-12.4": "grid_no_d2_banner",
 # GR-13
 "GR-13.1": "grid_footer_totals, grid_footer_cells_131_wide, grp_footer_on_screen, grp_axis_and_heading_texts",
 "GR-13.2": "grid_footer_totals",
 "GR-13.3": "grp_key_lines, grid_cell_tags_by_first_coins, grid_tick_every_52560_blocks",
 # GR-14
 "GR-14.1": "grp_panel_replaces_stub, grp_time_line_on_screen",
 "GR-14.2": "grp_scroll_inputs, grid_sticky_column_scrolls_sideways",
 "GR-14.3": "grp_panel_replaces_stub",
 "GR-14.4": "grid_scale_per_shortest_delta",
 # GR-15
 "GR-15.b1": "grp_cell_faces, grp_order_button_and_menu_look",
 "GR-15.b2": "grid_hover_card_selected_look_eases_on_pointer",
 "GR-15.b3": "grid_keyboard_changes_instant, grp_hover_card_look_and_stays",
 "GR-15.b4": "grid_keyboard_changes_instant, grp_hover_card_look_and_stays",
 # GR-16
 "GR-16.b1": "grp_handle_strip_and_disabled",
 # GR-17
 "GR-17.1": "grp_cell_amount_and_state, grid_footer_totals",
 "GR-17.2": "grid_variant_coins_lead_the_cell",
 "GR-17.3": "grid_variant_marks_geometry",
 "GR-17.3.s1": "grid_variant_marks_geometry",
 "GR-17.3.s2": "grid_variant_marks_geometry",
 "GR-17.4": "grid_variant_explainer_cites_boards, grid_variant_coins_lead_the_cell",
 "GR-17.5": "NOT:the variants spec and the wallet visual spec (GR-26)",
 # GR-18 paragraph
 "GR-18.p": "grp_gr18_texts_verbatim, grp_about_when",
 # GR-20 (errata): all applied by the build
 "GR-22.b1": "GATE:changed-tests",
 "GR-22.b2": "GATE:changed-tests",
}
R["GR-20.E-G10"] = "GATE:errata, grid_variant_marks_geometry"
R["GR-20.E-G12"] = "GATE:errata, grid_banner_variant_only, grid_banner_both_stacked, grid_banner_dismiss_each, grid_banner_confirmed_over_own_coins"
T = {  # GR-18 text id -> rows (the verbatim row is appended)
 "01": "grp_panel_replaces_stub", "02": "grp_axis_and_heading_texts", "03": "grp_earlier_button_on_screen, grid_window_starts_at_oldest_funded_epoch",
 "27": "grid_window_starts_at_oldest_funded_epoch", "04": "grid_no_funded_cell_subtitle", "05": "grp_earlier_button_on_screen",
 "06": "grp_axis_and_heading_texts", "07": "grp_axis_and_heading_texts", "08": "grp_axis_and_heading_texts", "09": "grp_axis_and_heading_texts, grid_tick_labels_thin",
 "10": "grp_axis_and_heading_texts", "11": "grid_rule_line_texts", "12": "grid_no_opening_cell", "13": "grid_refused_row, grid_rule_line_texts",
 "14": "grp_a11y_names", "15": "grid_cell_short_reading_lines", "16": "grid_cell_short_reading_lines", "17": "grid_cell_short_reading_lines",
 "18": "grid_cell_short_reading_lines", "19": "grid_empty_cell_ideal_x", "20": "grid_cell_short_reading_lines",
 "21": "grp_tag_table", "22": "grp_tag_table, grid_cell_tags_by_first_coins", "23": "grp_tag_table", "24": "grp_tag_table", "25": "grp_tag_table",
 "26": "grid_refused_row", "30": "grid_hover_card_texts", "31": "grid_hover_card_texts", "32": "grid_hover_card_texts",
 "33": "grid_hover_card_texts", "34": "grid_wait_cell_floor", "35": "grid_hover_card_texts", "36": "grid_hover_card_texts",
 "37": "grid_hover_card_texts", "38": "grid_hover_card_texts", "39": "grid_hover_card_texts", "40": "grid_hover_card_texts",
 "41": "grid_due_hover_by_target", "42": "grid_refused_row", "43": "grid_variant_coins_lead_the_cell", "44": "grid_variant_coins_lead_the_cell",
 "45": "grid_hover_card_texts", "46": "grid_order_menu_items", "47": "grid_order_menu_items", "48": "grid_order_menu_items", "49": "grid_order_menu_items",
 "50": "grp_order_button_and_menu_look", "51": "grid_order_menu_items", "52": "grp_a11y_names", "53": "grp_a11y_names", "54": "grp_handle_strip_and_disabled",
 "55": "grp_handle_strip_and_disabled", "56": "grid_cell_tags_by_first_coins", "57": "grid_move_announcement", "58": "grp_order_button_and_menu_look",
 "60": "NOT:the definitions build (GR-8.3 and GR-26)", "61": "NOT:the definitions build (GR-8.3 and GR-26)", "62": "NOT:the definitions build (GR-8.3 and GR-26)",
 "63": "NOT:the definitions build (GR-8.3 and GR-26)", "64": "NOT:the definitions build (GR-8.3 and GR-26)", "65": "NOT:the definitions build (GR-8.3 and GR-26)",
 "66": "grp_banner_on_screen, grid_banner_both_stacked", "67": "grp_banner_texts_and_set", "68": "grp_banner_texts_and_set", "69": "grp_banner_texts_and_set", "70": "grid_banner_open_button",
 "71": "grp_banner_on_screen", "72": "grp_footer_on_screen", "73": "grp_footer_on_screen", "74": "grid_footer_totals",
 "75": "grp_key_lines", "76": "grp_key_lines", "77": "grp_key_lines", "78": "grp_key_lines", "79": "grp_key_lines", "80": "grp_key_lines", "81": "grp_key_lines",
 "82": "grp_key_lines", "83": "grp_key_lines", "84": "grp_key_lines", "85": "grp_key_lines", "86": "grp_key_lines, grid_variant_explainer_cites_boards",
 "87": "grp_key_lines", "88": "grid_seconds_wait_cell_has_no_state", "89": "grid_more_marker_looks", "90": "grid_more_marker_looks", "91": "grid_more_marker_looks",
 "92": "grid_more_marker_looks", "93": "grid_more_marker_looks", "94": "grid_tick_every_52560_blocks", "95": "grid_cell_short_reading_lines",
 "96": "grp_about_when", "97": "grid_variant_coins_lead_the_cell", "98": "grid_variant_explainer_cites_boards", "99": "grid_calendar_date_placement_future",
 "100": "grid_calendar_cell_reading_line", "101": "grid_calendar_cell_reading_line", "102": "grid_calendar_cell_reading_line", "104": "grid_calendar_cell_past_date",
 "105": "grid_wait_cell_calendar_line", "106": "grid_wait_cell_calendar_line, grid_cell_both_dates", "107": "grid_wait_cell_calendar_line",
 "109": "grid_due_hover_by_target", "110": "grid_seconds_wait_cell_has_no_state", "111": "grid_no_opening_cell", "112": "grid_no_opening_cell",
 "113": "grid_wait_cell_floor", "114": "grid_wait_cell_floor", "115": "grid_wait_cell_floor", "116": "grid_wait_cell_floor, grp_regtest_wait_cell_floor",
 "117": "grid_banner_variant_only", "118": "grid_banner_variant_only", "119": "grid_banner_variant_only_several, grid_banner_both_stacked",
}


def rows_for(key, i):
    for k in (key + "#%d" % i,):
        if k in R:
            return R[k]
    best = None
    for k in R:
        m = re.match(r"^(.*)#(\d+)-$", k)
        if m and m.group(1) == key and i >= int(m.group(2)):
            best = R[k]
    if best:
        return best
    if key.startswith("GR-18.T-GR-"):
        n = key[len("GR-18.T-GR-"):].lstrip("0") or "0"
        n = key[len("GR-18.T-GR-"):]
        r = T[n]
        return r if r.startswith("NOT:") else r + ", " + V
    if key.startswith("GR-20.E-G"):
        return R.get(key, "GATE:errata")
    if key.startswith("GR-23."):
        return key[len("GR-23."):]
    return R[key]


def main():
    spec = open(sys.argv[1], encoding="utf-8").read().split("\n")
    print("# Coverage map of the grid build plan: spec line, section, quote (the sentence's first words, verbatim, whitespace-normalised), rows.")
    print("# Row tags: a spec TRACE row (grid_...), a plan row (grp_...), GATE:<errata|changed-tests|followups>, NOT:<owner>. Made by scripts/plan-grid-cov-gen.py.")
    print("# Tab-separated: line, section, quote, rows. The gate checks every sentence of GR-2..GR-18, GR-20, GR-22, GR-23 starts a quote.")
    sents, _norm, _lo = U.sentences(spec)
    for key, i, ln, q, _s in sents:
        print("\t".join([str(ln), key.split(".")[0], q, rows_for(key, i)]))


main()
