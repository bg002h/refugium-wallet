//! Theme size tokens (ruling 2026-11-22, amendment 2026-11-24 point 3): spacing,
//! radii, type scale and control sizes live on the `Theme` global in
//! `ui/theme.slint`, and the other `.slint` files hold no literal for a value that
//! has a token. A ratchet: it reads the sources, so it needs no window.
//!
//! What a hit is: inside the value of one of the named properties, an integer
//! `Npx` literal that is a whole operand (the text before it, ignoring blanks, is
//! the start of the value, `?` or `:`). `root.radius + 4px` is an offset, not a
//! stand-in for a token, and is not a hit. `//` comments are stripped first.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::{Path, PathBuf};

fn ui_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../mr-gui-ui/ui")
}

fn slint_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            slint_files(&p, out);
        } else if p.extension().is_some_and(|e| e == "slint") {
            out.push(p);
        }
    }
}

/// Drops `//` comments (outside string literals), keeping every newline.
fn strip_comments(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    for line in src.lines() {
        let mut in_str = false;
        let mut prev = ' ';
        let mut cut = line.len();
        for (i, c) in line.char_indices() {
            if c == '"' {
                in_str = !in_str;
            } else if !in_str && c == '/' && prev == '/' {
                cut = i - 1;
                break;
            }
            prev = c;
        }
        out.push_str(&line[..cut]);
        out.push('\n');
    }
    out
}

fn is_ident(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '-' || c == '_'
}

#[derive(Debug)]
struct Hit {
    file: String,
    line: usize,
    prop: String,
    px: u32,
}

/// A scanned file's path as the allowlists spell it: `/` separators on every OS.
fn slash(rel: &str) -> String {
    rel.replace('\\', "/")
}

#[test]
fn nightly_windows_rel_path_uses_forward_slashes() {
    assert_eq!(slash("dashboard\\grid.slint"), "dashboard/grid.slint");
    assert_eq!(slash("round/create.slint"), "round/create.slint");
}

/// Every whole-operand integer `Npx` literal in the value of `props`, in every
/// `.slint` file but `theme.slint`, whose value is in `flag`.
fn scan(props: &[&str], flag: &[u32]) -> Vec<Hit> {
    let mut files = Vec::new();
    slint_files(&ui_dir(), &mut files);
    let mut hits = Vec::new();
    for f in files {
        if f.file_name().is_some_and(|n| n == "theme.slint") {
            continue;
        }
        let rel = f.strip_prefix(ui_dir()).unwrap().display().to_string();
        let rel = slash(&rel);
        let src = strip_comments(&fs::read_to_string(&f).unwrap());
        let chars: Vec<char> = src.chars().collect();
        let mut i = 0;
        let mut line = 1;
        while i < chars.len() {
            if chars[i] == '\n' {
                line += 1;
            }
            let boundary = i == 0 || !is_ident(chars[i - 1]);
            let hit_prop = props.iter().find(|p| {
                boundary && chars[i..].starts_with(&p.chars().collect::<Vec<_>>()) && {
                    let mut j = i + p.len();
                    while j < chars.len() && chars[j] == ' ' {
                        j += 1;
                    }
                    j < chars.len() && chars[j] == ':' && chars.get(j + 1) != Some(&':')
                }
            });
            let Some(prop) = hit_prop else {
                i += 1;
                continue;
            };
            let mut j = i + prop.len();
            while chars[j] != ':' {
                j += 1;
            }
            j += 1;
            let start = j;
            while j < chars.len() && chars[j] != ';' {
                j += 1;
            }
            let value: String = chars[start..j].iter().collect();
            let vc: Vec<char> = value.chars().collect();
            let mut k = 0;
            while k < vc.len() {
                if vc[k].is_ascii_digit() && (k == 0 || !(is_ident(vc[k - 1]) || vc[k - 1] == '.'))
                {
                    let mut e = k;
                    while e < vc.len() && (vc[e].is_ascii_digit() || vc[e] == '.') {
                        e += 1;
                    }
                    let num: String = vc[k..e].iter().collect();
                    let is_px = vc[e..].starts_with(&['p', 'x'])
                        && !vc.get(e + 2).is_some_and(|c| is_ident(*c));
                    let before = vc[..k].iter().rev().find(|c| **c != ' ' && **c != '\n');
                    let operand = matches!(before, None | Some('?') | Some(':'));
                    if is_px
                        && operand
                        && let Ok(px) = num.parse::<u32>()
                        && flag.contains(&px)
                    {
                        let nl = vc[..k].iter().filter(|c| **c == '\n').count();
                        hits.push(Hit {
                            file: rel.clone(),
                            line: line + nl,
                            prop: prop.to_string(),
                            px,
                        });
                    }
                    k = e;
                } else {
                    k += 1;
                }
            }
            line += value.matches('\n').count();
            i = j;
        }
    }
    hits
}

/// The `out property <length> NAME: Npx;` rows of `theme.slint`.
fn theme_lengths() -> Vec<(String, String)> {
    let src = strip_comments(&fs::read_to_string(ui_dir().join("theme.slint")).unwrap());
    let mut rows = Vec::new();
    for l in src.lines() {
        let l = l.trim();
        if let Some(rest) = l.strip_prefix("out property <length> ") {
            let (name, val) = rest.split_once(':').unwrap();
            rows.push((
                name.trim().to_string(),
                val.trim().trim_end_matches(';').to_string(),
            ));
        }
    }
    rows
}

fn assert_tokens(expect: &[(&str, &str)]) {
    let rows = theme_lengths();
    for (name, val) in expect {
        let got = rows.iter().find(|(n, _)| n == name);
        assert_eq!(
            got.map(|(_, v)| v.as_str()),
            Some(*val),
            "Theme.{name} must be {val}"
        );
    }
}

fn assert_none(what: &str, hits: &[Hit]) {
    let mut msg = format!("{} literal(s) that have a token ({what}):\n", hits.len());
    for h in hits.iter().take(40) {
        msg.push_str(&format!("  {}:{} {}: {}px\n", h.file, h.line, h.prop, h.px));
    }
    assert!(hits.is_empty(), "{msg}");
}

// Item 1: spacing.
const SPACING_TOKENS: [(&str, &str); 12] = [
    ("sp-2", "2px"),
    ("sp-4", "4px"),
    ("sp-6", "6px"),
    ("sp-8", "8px"),
    ("sp-10", "10px"),
    ("sp-12", "12px"),
    ("sp-14", "14px"),
    ("sp-16", "16px"),
    ("sp-18", "18px"),
    ("sp-20", "20px"),
    ("sp-24", "24px"),
    ("sp-32", "32px"),
];
const SPACING_PROPS: [&str; 6] = [
    "spacing",
    "padding",
    "padding-left",
    "padding-right",
    "padding-top",
    "padding-bottom",
];
const SPACING_VALUES: [u32; 12] = [2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 24, 32];
// Allowlist (stay literal): 0px, and the off-scale 3, 5, 9, 11, 22, 28 (design
// follow-up), plus every value that has no token (1, 26, 30, 40, 48, ...).
const SPACING_ALLOW: [u32; 6] = [3, 5, 9, 11, 22, 28];

#[test]
fn item1_theme_has_the_twelve_spacing_tokens() {
    assert_tokens(&SPACING_TOKENS);
}

#[test]
fn item1_no_spacing_or_padding_literal_has_a_token() {
    assert!(SPACING_ALLOW.iter().all(|v| !SPACING_VALUES.contains(v)));
    assert_none("spacing/padding", &scan(&SPACING_PROPS, &SPACING_VALUES));
}

// Item 2: radii.
const RADIUS_TOKENS: [(&str, &str); 7] = [
    ("r-4", "4px"),
    (
        "r-8",
        r#"dashboard-view == "Register" ? 4px : dashboard-view == "Cards" ? 12px : 8px"#,
    ),
    (
        "r-10",
        r#"dashboard-view == "Register" ? 4px : dashboard-view == "Cards" ? 14px : 10px"#,
    ),
    (
        "r-12",
        r#"dashboard-view == "Register" ? 4px : dashboard-view == "Cards" ? 16px : 12px"#,
    ),
    (
        "r-14",
        r#"dashboard-view == "Register" ? 4px : dashboard-view == "Cards" ? 18px : 14px"#,
    ),
    (
        "r-16",
        r#"dashboard-view == "Register" ? 4px : dashboard-view == "Cards" ? 20px : 16px"#,
    ),
    ("r-pill", "999px"),
];
const RADIUS_VALUES: [u32; 7] = [4, 8, 10, 12, 14, 16, 999];
// Allowlist (stay literal): 2, 3, 5, 6, 9, 11, 18, 40 (off-scale or three uses
// or fewer; design follow-up), and every scaled fractional radius.
const RADIUS_ALLOW: [u32; 8] = [2, 3, 5, 6, 9, 11, 18, 40];

#[test]
fn item2_theme_has_the_seven_radius_tokens() {
    assert_tokens(&RADIUS_TOKENS);
}

#[test]
fn item2_no_border_radius_literal_has_a_token() {
    assert!(RADIUS_ALLOW.iter().all(|v| !RADIUS_VALUES.contains(v)));
    assert_none("border-radius", &scan(&["border-radius"], &RADIUS_VALUES));
}

// Item 3: type scale. The roles share no value, so each literal has exactly one
// token; 12, 14 and 15 are the EXISTING tag-min, body-min and body-size.
const TYPE_TOKENS: [(&str, &str); 13] = [
    ("fs-caption", "13px"),
    ("fs-label", "16px"),
    ("fs-h-modal", "17px"),
    ("fs-h-card", "19px"),
    ("fs-h-section", "20px"),
    ("fs-h-sub", "22px"),
    ("fs-numeral", "24px"),
    ("fs-title-wallet", "26px"),
    ("fs-title-wizard", "30px"),
    (
        "fs-title-page",
        r#"dashboard-view == "Register" ? 28px : dashboard-view == "Guided" ? 38px : 34px"#,
    ),
    ("tag-min", "12px"),
    ("body-min", "14px"),
    ("body-size", "15px"),
];
const TYPE_VALUES: [u32; 13] = [12, 13, 14, 15, 16, 17, 19, 20, 22, 24, 26, 30, 34];
// Allowlist (stay literal): 9, 10, 18, 28 (off-scale, three uses or fewer).
const TYPE_ALLOW: [u32; 4] = [9, 10, 18, 28];

#[test]
fn item3_theme_has_the_type_scale_tokens() {
    assert_tokens(&TYPE_TOKENS);
}

#[test]
fn item3_no_font_size_literal_has_a_token() {
    assert!(TYPE_ALLOW.iter().all(|v| !TYPE_VALUES.contains(v)));
    assert_none("font-size", &scan(&["font-size"], &TYPE_VALUES));
}

// Item 4: control sizes, migrated by ROLE (an element that IS that control), never by
// value alone. A literal of the same value in another role stays and is named in
// CONTROL_ALLOW with its reason. The scan counts (file, property, px) triples, so the
// test fails on a migrated pair coming back and on any new literal not named here.
const CONTROL_TOKENS: [(&str, &str); 7] = [
    ("rail-w", "88px"),
    ("rail-item-h", "60px"),
    ("topbar-h", "52px"),
    ("node-mark-h", "40px"),
    ("disc", "36px"),
    ("tile", "96px"),
    ("min-target", "44px"),
];
const CONTROL_PROPS: [&str; 6] = [
    "width",
    "height",
    "min-height",
    "min-width",
    "rail-w",
    "bar-h",
];
const CONTROL_VALUES: [u32; 7] = [88, 60, 52, 40, 36, 96, 44];
// (file, property, px, count, reason). grid.slint is not touched (data-driven geometry).
const CONTROL_ALLOW: [(&str, &str, u32, usize, &str); 21] = [
    (
        "dashboard/station-map.slint",
        "height",
        52,
        1,
        "gap between the rails and legend in the reference artwork",
    ),
    ("widgets.slint", "width", 88, 1, "inline wordmark artwork"),
    (
        "dashboard/grid.slint",
        "height",
        44,
        5,
        "grid geometry, not touched",
    ),
    (
        "dashboard/grid.slint",
        "width",
        44,
        2,
        "grid geometry, not touched",
    ),
    (
        "dashboard/grid.slint",
        "width",
        96,
        2,
        "grid geometry, not touched",
    ),
    (
        "dashboard/grid.slint",
        "height",
        40,
        1,
        "grid geometry, not touched",
    ),
    (
        "intro.slint",
        "width",
        44,
        1,
        "Cell is a display shape, not a control",
    ),
    (
        "help.slint",
        "height",
        44,
        1,
        "DefWord is a word display, not a button (R1, unsure: left)",
    ),
    (
        "help.slint",
        "width",
        52,
        1,
        "HelpSwitch width: a width, not the top bar",
    ),
    (
        "shell.slint",
        "min-height",
        52,
        1,
        "the footer bar, not the top bar",
    ),
    (
        "dashboard/dashboard.slint",
        "width",
        36,
        2,
        "a chart bar, not a disc",
    ),
    (
        "round/action.slint",
        "height",
        96,
        0,
        "the transaction panel grows from Theme.tile to fit its contents",
    ),
    ("wallet.slint", "width", 96, 2, "a WHEN column width"),
    (
        "round/restore.slint",
        "min-height",
        96,
        1,
        "a multi-line field, not a tile",
    ),
    (
        "round/create.slint",
        "min-height",
        96,
        1,
        "a multi-line field, not a tile",
    ),
    (
        "round/create.slint",
        "min-width",
        44,
        1,
        "a width stays literal (R2)",
    ),
    (
        "round/create.slint",
        "height",
        44,
        0,
        "moved to Theme.min-target (TickBox)",
    ),
    ("rail.slint", "width", 88, 0, "moved to Theme.rail-w"),
    ("rail.slint", "bar-h", 52, 0, "moved to Theme.topbar-h"),
    ("wizard/parts.slint", "width", 36, 0, "moved to Theme.disc"),
    (
        "wallet.slint",
        "height",
        96,
        0,
        "moved to Theme.tile (DateTile)",
    ),
];

#[test]
fn item4_theme_has_the_control_size_tokens() {
    assert_tokens(&CONTROL_TOKENS);
}

#[test]
fn item4_control_literals_are_exactly_the_allowlist() {
    let hits = scan(&CONTROL_PROPS, &CONTROL_VALUES);
    let mut got: std::collections::BTreeMap<(String, String, u32), usize> = Default::default();
    for h in &hits {
        *got.entry((h.file.clone(), h.prop.clone(), h.px))
            .or_default() += 1;
    }
    let mut want: std::collections::BTreeMap<(String, String, u32), usize> = Default::default();
    for (f, p, px, n, _why) in CONTROL_ALLOW {
        if n > 0 {
            want.insert((f.to_string(), p.to_string(), px), n);
        }
    }
    let mut msg = String::new();
    for (k, n) in &got {
        if want.get(k) != Some(n) {
            msg.push_str(&format!("  {k:?} found {n}, allowed {:?}\n", want.get(k)));
        }
    }
    for (k, n) in &want {
        if !got.contains_key(k) {
            msg.push_str(&format!("  {k:?} allowed {n}, found none\n"));
        }
    }
    assert!(
        msg.is_empty(),
        "control-size literals differ from the allowlist:\n{msg}"
    );
}
