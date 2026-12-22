//! Studio factory phase 0 (SP-2.2): every item of a words file follows the move rule. The test reads
//! the source text line by line: top-level items only, outside `#[cfg(test)]`.

use std::path::Path;

/// The words files in the order of `src/lib.rs` (SP-2.2).
const FILES: [&str; 14] = [
    "shell",
    "balance",
    "create",
    "dashboard",
    "grid",
    "kits_page",
    "kits_care",
    "kits",
    "restore",
    "saveload",
    "send",
    "wallet",
    "wizard",
    "variants",
];

/// The source with comments and the insides of string and char literals blanked (newlines kept), so
/// that braces and `::` inside a text do not count.
fn masked(src: &str) -> String {
    let b: Vec<char> = src.chars().collect();
    let mut out = b.clone();
    let blank = |out: &mut Vec<char>, from: usize, to: usize| {
        for c in &mut out[from..to] {
            if *c != '\n' {
                *c = ' ';
            }
        }
    };
    let mut i = 0;
    while i < b.len() {
        let rest: String = b[i..b.len().min(i + 12)].iter().collect();
        if rest.starts_with("//") {
            let mut j = i;
            while j < b.len() && b[j] != '\n' {
                j += 1;
            }
            blank(&mut out, i, j);
            i = j;
        } else if rest.starts_with("/*") {
            let (mut depth, mut j) = (1, i + 2);
            while j < b.len() && depth > 0 {
                let two: String = b[j..b.len().min(j + 2)].iter().collect();
                if two == "/*" {
                    depth += 1;
                    j += 2;
                } else if two == "*/" {
                    depth -= 1;
                    j += 2;
                } else {
                    j += 1;
                }
            }
            blank(&mut out, i, j);
            i = j;
        } else if b[i] == '"'
            || rest.starts_with("r\"")
            || rest.starts_with("r#")
            || rest.starts_with("b\"")
        {
            let prefix_ok = i == 0 || !(b[i - 1].is_alphanumeric() || b[i - 1] == '_');
            let raw = rest.starts_with("r\"") || rest.starts_with("r#");
            if !prefix_ok && b[i] != '"' {
                i += 1;
                continue;
            }
            let mut j = i;
            let mut hashes = 0;
            if raw {
                j += 1;
                while b[j] == '#' {
                    hashes += 1;
                    j += 1;
                }
            } else if b[j] == 'b' {
                j += 1;
            }
            j += 1; // the opening quote
            let start = j;
            if raw {
                let close: String = std::iter::once('"')
                    .chain(std::iter::repeat_n('#', hashes))
                    .collect();
                while j < b.len()
                    && !b[j..]
                        .iter()
                        .take(close.len())
                        .collect::<String>()
                        .eq(&close)
                {
                    j += 1;
                }
                blank(&mut out, start, j);
                i = j + close.len();
            } else {
                while j < b.len() && b[j] != '"' {
                    j += if b[j] == '\\' { 2 } else { 1 };
                }
                blank(&mut out, start, j.min(b.len()));
                i = j + 1;
            }
        } else if b[i] == '\'' {
            if b.get(i + 1) == Some(&'\\') {
                let mut j = i + 2;
                while j < b.len() && b[j] != '\'' {
                    j += 1;
                }
                blank(&mut out, i + 1, j);
                i = j + 1;
            } else if b.get(i + 2) == Some(&'\'') {
                blank(&mut out, i + 1, i + 2);
                i += 3;
            } else {
                i += 1;
            }
        } else {
            i += 1;
        }
    }
    out.into_iter().collect()
}

struct Item {
    /// 1-based line of the item's first line (its attributes included).
    line: usize,
    /// The masked text of the item.
    text: String,
}

/// The top-level items: a run of lines that starts at depth 0 and ends at depth 0 on a line ending `;` or
/// `}`; attribute-only runs belong to the item that follows.
fn items(src: &str) -> Vec<Item> {
    let m = masked(src);
    let mut out = Vec::new();
    let (mut depth, mut cur): (i32, Option<Item>) = (0, None);
    for (n, line) in m.lines().enumerate() {
        if cur.is_none() {
            if line.trim().is_empty() {
                continue;
            }
            cur = Some(Item {
                line: n + 1,
                text: String::new(),
            });
        }
        if let Some(it) = cur.as_mut() {
            it.text.push_str(line);
            it.text.push('\n');
        }
        for c in line.chars() {
            match c {
                '{' | '(' | '[' => depth += 1,
                '}' | ')' | ']' => depth -= 1,
                _ => {}
            }
        }
        let t = line.trim_end();
        let Some(it) = cur.as_ref() else { continue };
        let body = strip_attrs(&it.text);
        if depth == 0 && !body.trim().is_empty() && (t.ends_with(';') || t.ends_with('}')) {
            out.extend(cur.take());
        }
    }
    out
}

/// The text without its leading outer attributes.
fn strip_attrs(text: &str) -> String {
    let mut rest = text.trim_start();
    while rest.starts_with("#[") || rest.starts_with("#![") {
        let (mut depth, mut end) = (0, 0);
        for (i, c) in rest.char_indices() {
            match c {
                '[' => depth += 1,
                ']' => {
                    depth -= 1;
                    if depth == 0 {
                        end = i + 1;
                        break;
                    }
                }
                _ => {}
            }
        }
        rest = rest[end..].trim_start();
    }
    rest.to_owned()
}

/// Why the item breaks the move rule, if it does.
fn offence(it: &Item) -> Option<String> {
    let flat = it.text.replace(' ', "");
    if flat.contains("cfg(test)") {
        return Some("a #[cfg(test)] item".into());
    }
    let body = strip_attrs(&it.text);
    let head = body.trim_start();
    if let Some(u) = head.strip_prefix("use ") {
        let first = u.trim_start().split("::").next().unwrap_or("").trim();
        if !["std", "core", "alloc"].contains(&first) {
            return Some(format!("a use of the path `{first}`"));
        }
        return None;
    }
    let is_item = ["pub const ", "pub static ", "pub fn ", "pub const fn "]
        .iter()
        .any(|p| head.starts_with(p));
    if !is_item {
        return Some("an item that is not a `pub` const, static or fn".into());
    }
    for (i, _) in body.match_indices("::") {
        let before = &body[..i];
        let start = before
            .rfind(|c: char| !(c.is_alphanumeric() || c == '_'))
            .map_or(0, |p| p + 1);
        let seg = &before[start..];
        let prefixed = before[..start].ends_with("::");
        if prefixed || seg.is_empty() {
            continue;
        }
        let lower_path = seg.chars().next().is_some_and(char::is_lowercase)
            && !matches!(
                seg,
                "u8" | "u16"
                    | "u32"
                    | "u64"
                    | "u128"
                    | "usize"
                    | "i8"
                    | "i16"
                    | "i32"
                    | "i64"
                    | "i128"
                    | "isize"
                    | "f32"
                    | "f64"
                    | "str"
                    | "char"
                    | "bool"
            );
        if matches!(seg, "crate" | "super" | "self") {
            return Some(format!("the path `{seg}::`"));
        }
        if lower_path && !matches!(seg, "std" | "core" | "alloc") {
            return Some(format!("a path through `{seg}::`, not std, core or alloc"));
        }
    }
    None
}

/// SP-2.2 (the move rule), SP-2.7: the words files hold items, and every item is a `pub` const, static or fn
/// that names no `crate::`, `super::` or `self::` path, no `use` of a non-std path, and is not test code.
#[test]
fn words_files_follow_the_move_rule() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let lib = std::fs::read_to_string(dir.join("lib.rs")).unwrap();
    let mods: Vec<&str> = lib
        .lines()
        .filter_map(|l| {
            l.trim()
                .strip_prefix("pub mod ")
                .and_then(|m| m.strip_suffix(';'))
        })
        .collect();
    assert_eq!(
        mods, FILES,
        "src/lib.rs holds the `pub mod` lines in the order of SP-2.2"
    );
    let mut problems = Vec::new();
    let mut empty = Vec::new();
    let mut total = 0;
    for f in FILES {
        let path = format!("{f}.rs");
        let src = std::fs::read_to_string(dir.join(&path)).unwrap();
        let found = items(&src);
        total += found.len();
        if found.is_empty() {
            empty.push(format!("{path} holds 0 items"));
        }
        if let Some((it, why)) = found.iter().find_map(|it| offence(it).map(|w| (it, w))) {
            problems.push(format!("{path}:{}: {why}", it.line));
        }
    }
    assert!(
        problems.is_empty(),
        "items that break the move rule: {problems:?}"
    );
    assert!(total > 0, "the words files hold no item: {empty:?}");
}

/// The `pub fn` names of the crate at the wallet main step W6 was cut from (35e57d39): moved by the
/// W2 move rule, so their parameter types are not the B-18 ones.
const FNS_BEFORE_B18: [&str; 77] = [
    "approve_saved_note",
    "back_to",
    "caption_both",
    "card_at",
    "card_at_both",
    "card_calendar_floor",
    "card_date",
    "card_date_both",
    "card_date_calendar",
    "card_line_refusal",
    "card_on",
    "card_open_calendar",
    "card_open_calendar_named",
    "card_open_epoch",
    "card_open_epoch_named",
    "card_open_wait_left",
    "card_since",
    "card_since_both",
    "card_wait",
    "card_wait_calendar",
    "card_wait_unconfirmed",
    "ceiling_line",
    "check_in_sitting",
    "check_waits",
    "d_unknown",
    "deposits_calendar_date",
    "deposits_calendar_floor",
    "deposits_epoch_date",
    "deposits_ordered",
    "details",
    "disagree_for",
    "earlier_deadline",
    "elapsed_line",
    "fill",
    "fold_label",
    "gloss",
    "held_by",
    "holder_sitting_outstanding",
    "holder_way_out",
    "kind_floor",
    "kind_wait",
    "kind_wait_dated",
    "label_refusal",
    "lead_deposits",
    "lead_line",
    "longest_lead_offer",
    "mint_waits",
    "no_member_for",
    "no_unused_for",
    "none_receivable",
    "not_deposit_epoch",
    "one_setup_text",
    "open_deposit_epoch",
    "opens_both",
    "opens_wait_calendar",
    "path_waits",
    "plate_recheck",
    "plate_refusal",
    "r2_none_line",
    "read_scanning_text",
    "receive_waits_for",
    "record_cancelled_text",
    "record_refusal",
    "record_unwritable_text",
    "replace_question",
    "row_confirmed",
    "row_unconfirmed",
    "save_failed",
    "saved_to",
    "scanning_text",
    "signer_gap",
    "slip132_refusal",
    "unplaced_line",
    "use_longest_lead",
    "w2_pc_02",
    "wallet_unusable_text",
    "waypoint_move",
];

/// The parameter list of each `pub fn` of a words file: (name, the text between its parentheses).
fn signatures(src: &str) -> Vec<(String, String)> {
    let m = masked(src);
    let mut out = Vec::new();
    for (at, _) in m.match_indices("fn ") {
        let line = m[..at].rsplit('\n').next().unwrap_or("");
        if !matches!(line.trim(), "pub" | "pub const") {
            continue;
        }
        let rest = &m[at + 3..];
        let Some(open) = rest.find('(') else { continue };
        let mut depth = 0;
        for (i, c) in rest[open..].char_indices() {
            match c {
                '(' => depth += 1,
                ')' => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                out.push((rest[..open].to_owned(), rest[open + 1..open + i].to_owned()));
                break;
            }
        }
    }
    out
}

/// SP-2.7: a moved format string is a `pub fn` whose arguments are `&str` or `impl std::fmt::Display`.
#[test]
fn words_moved_format_strings_take_str_or_display() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut problems = Vec::new();
    for f in FILES {
        let src = std::fs::read_to_string(dir.join(format!("{f}.rs"))).unwrap();
        for (name, params) in signatures(&src) {
            if FNS_BEFORE_B18.contains(&name.as_str()) {
                continue;
            }
            for p in params.split(',').map(str::trim).filter(|p| !p.is_empty()) {
                let ty = p.split_once(':').map_or("", |(_, t)| t.trim());
                if ty != "&str" && ty != "impl std::fmt::Display" {
                    problems.push(format!("{f}.rs: {name}({p})"));
                }
            }
        }
    }
    assert!(
        problems.is_empty(),
        "parameters that are not &str or impl std::fmt::Display: {problems:?}"
    );
}
