//! The plain spending-conditions line of a Balance row and a Send From item
//! (UI §12.2 and §12.3 [W3e]; walk W3e, Brian 2026-11-17 "Plain words +
//! details"): mr's member label in words, one "<who>: <when>" per spending
//! path, " · " between them. `None` when the label is not a form this rule
//! reads: the screen then shows mr's label itself, unfolded.

use super::title::{HEIR, LEAD_ONE, NO_KEY, ONE_KEY};

/// Between two paths.
pub const PLAIN_SEP: &str = " · ";
/// A path with no lock, or one already open when mr wrote the label.
pub const ANY_TIME: &str = "any time";

/// `"@3"` -> 1 key; `"@0, @1"` -> 2 of 2; `"2 of @0, @1, @2"` -> 2 of 3;
/// `"no key"` -> 0. Any other form (a mandatory key plus a group, "one of
/// ... or ...") -> `None`.
pub(crate) fn keys_of(keys: &str) -> Option<(usize, usize)> {
    let seats = |t: &str| -> Option<usize> {
        let v: Vec<&str> = t.split(", ").collect();
        v.iter()
            .all(|s| {
                s.strip_prefix('@')
                    .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
            })
            .then_some(v.len())
    };
    if keys == "no key" {
        return Some((0, 0));
    }
    if let Some((m, rest)) = keys.split_once(" of ") {
        let m: usize = m.parse().ok()?;
        let n = seats(rest)?;
        return (m >= 1 && m <= n).then_some((m, n));
    }
    let n = seats(keys)?;
    Some((n, n))
}

/// The year of a `YYYY-MM-DD` date.
fn year(d: &str) -> Option<&str> {
    let b = d.as_bytes();
    (b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && d.bytes().filter(u8::is_ascii_digit).count() == 8)
        .then(|| &d[..4])
}

fn whole(t: &str) -> Option<i128> {
    let digits: String = t.chars().filter(|c| *c != ',').collect();
    (!digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
        .then(|| digits.parse().ok())?
}

/// Seconds waits use a day estimate from one day onward.
fn seconds_after_deposit(seconds: i128) -> String {
    if seconds >= 86_400 {
        refugium_words::balance::about_after_each_deposit(mr_codec::hot::days_text(seconds))
    } else {
        refugium_words::balance::after_each_deposit_3(
            mr_codec::tip::fmt_int(seconds),
            if seconds == 1 { "" } else { "s" },
            "second",
        )
    }
}

/// One lock of mr's (`member_unlocks`, mr-codec export.rs) in words.
fn lock_words(w: &str) -> Option<String> {
    lock_words_for(w, false)
}

fn lock_words_for(w: &str, send: bool) -> Option<String> {
    if w == "any time" {
        return Some(ANY_TIME.to_owned());
    }
    if let Some(rest) = w.strip_prefix("each UTXO's confirmation + ") {
        // Keep the short form used by earlier labels. If a range is present,
        // require the exact interval for this count before describing the wait.
        let head = rest.split_once(" (").map_or(rest, |(h, _)| h);
        let (digits, unit) = head.rsplit_once(' ')?;
        let n = whole(digits)?;
        match unit {
            "block" | "blocks" if (1..=65_535).contains(&n) => {
                let wait = mr_codec::hot::blocks_wait_text(n);
                if rest != wait && rest != mr_codec::tip::count_noun(n, "block") {
                    return None;
                }
                return Some(refugium_words::balance::after_each_deposit_2(wait));
            }
            "second" | "seconds"
                if (1..=65_535 * 512).contains(&n)
                    && rest == mr_codec::tip::count_noun(n, "second") =>
            {
                // Send must quote the same wait as the signer choice and the holder's page.
                if send && n % 512 == 0 {
                    let units = u32::try_from(n / 512).ok()?;
                    let wait =
                        crate::send::timing::wait_text(crate::send::timing::TIME_FLAG | units);
                    return Some(refugium_words::balance::after_each_deposit_2(wait));
                }
                return Some(seconds_after_deposit(n));
            }
            _ => return None,
        }
    }
    let rest = w.strip_prefix("from ")?;
    if let Some(h) = rest.strip_prefix("height ") {
        let (h, note) = match h.split_once(" (") {
            Some((h, n)) => (h, Some(n.strip_suffix(')')?)),
            None => (h, None),
        };
        whole(h)?;
        return match note {
            None => Some(refugium_words::balance::from_block(h)),
            Some("reached") | Some("any time, an open row") => Some(ANY_TIME.to_owned()),
            Some("estimated after the year 9999") => Some("after the year 9999".to_owned()),
            Some(n) => {
                let (a, b) = n.strip_prefix("estimated between ")?.split_once(" and ")?;
                let (a, b) = (year(a)?, year(b)?);
                Some(if a == b {
                    format!("from about {a}")
                } else {
                    format!("from about {a}-{b}")
                })
            }
        };
    }
    year(rest)?;
    Some(format!("from {rest}"))
}

/// mr's locks of one path, split at each " and " outside parentheses (a
/// height's band, "estimated between A and B", holds one).
pub(crate) fn locks(w: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut depth, mut start, b) = (0i32, 0usize, w.as_bytes());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'(' => depth += 1,
            b')' => depth -= 1,
            b' ' if depth == 0 && w[i..].starts_with(" and ") => {
                out.push(&w[start..i]);
                i += 5;
                start = i;
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    out.push(&w[start..]);
    out
}

/// One path part, `<keys> <when>`: its keys (count, quorum) and its words.
fn path_part(p: &str, send: bool) -> Option<((usize, usize), String)> {
    let cut = p.match_indices(' ').map(|(i, _)| i).find(|&i| {
        let r = &p[i + 1..];
        r == "any time" || r.starts_with("from ") || r.starts_with("each UTXO's confirmation + ")
    })?;
    let keys = keys_of(&p[..cut])?;
    let w = &p[cut + 1..];
    let when = if send {
        locks(w)
            .into_iter()
            .map(|l| lock_words_for(l, true))
            .collect::<Option<Vec<_>>>()?
            .join(" and ")
    } else {
        when_words(w)?
    };
    Some((keys, when))
}

/// mr's locks of one path in words.
pub(crate) fn when_words(w: &str) -> Option<String> {
    let when: Option<Vec<String>> = locks(w).into_iter().map(lock_words).collect();
    Some(when?.join(" and "))
}

/// mr's member label in plain words (see the module's doc). `roles_known`:
/// a later one-key path is an heir's (as the title line's words).
pub fn plain_conditions(label: &str, roles_known: bool) -> Option<String> {
    conditions(label, roles_known, false)
}
pub(crate) fn conditions(label: &str, roles_known: bool, send: bool) -> Option<String> {
    let lines: Vec<String> = paths_for(label, roles_known, send)?
        .into_iter()
        .map(|(who, when, _)| format!("{who}: {when}"))
        .collect();
    Some(lines.join(PLAIN_SEP))
}

/// The role word of each path of `label` that ends ` any time`, in label order (canvas Q19: the
/// Send Review's "Not signed" line prints these, never mr's "@0"). `None` when the plain rule
/// cannot read the label: the caller prints mr's parts as they are.
pub fn any_time_who(label: &str, roles_known: bool) -> Option<Vec<String>> {
    Some(
        plain_paths(label, roles_known)?
            .into_iter()
            .filter(|(_, _, any)| *any)
            .map(|(who, _, _)| who)
            .collect(),
    )
}

/// Each path as (who, when, whether the path is an any-time one).
pub(crate) fn plain_paths(label: &str, roles_known: bool) -> Option<Vec<(String, String, bool)>> {
    paths_for(label, roles_known, false)
}
fn paths_for(label: &str, roles_known: bool, send: bool) -> Option<Vec<(String, String, bool)>> {
    let parts: Vec<&str> = label.split("; ").collect();
    let (head, rest) = parts.split_first()?;
    let (shape, paths) = rest.split_last()?;
    if !head.starts_with("member (") || !head.contains(": chain ") || !shape.starts_with("shape ") {
        return None;
    }
    if paths.is_empty() {
        return None;
    }
    let mut out: Vec<(String, String, bool)> = Vec::new();
    for (i, p) in paths.iter().enumerate() {
        let ((m, n), when) = path_part(p, send)?;
        let who = match (i, n) {
            (_, 0) => NO_KEY.to_owned(),
            (0, 1) => LEAD_ONE.to_owned(),
            (_, 1) if roles_known => capital(HEIR),
            (_, 1) => capital(ONE_KEY),
            _ => format!("{m}-of-{n}"),
        };
        out.push((who, when, p.ends_with(" any time")));
    }
    let mut seen: Vec<(String, usize)> = Vec::new();
    for (w, _, _) in &out {
        match seen.iter_mut().find(|(x, _)| x == w) {
            Some((_, c)) => *c += 1,
            None => seen.push((w.clone(), 1)),
        }
    }
    let mut nth: Vec<(String, usize)> = Vec::new();
    let lines: Vec<(String, String, bool)> = out
        .into_iter()
        .map(|(w, when, any)| {
            let total = seen.iter().find(|(x, _)| *x == w).map_or(1, |(_, c)| *c);
            let who = if total > 1 {
                let k = match nth.iter_mut().find(|(x, _)| *x == w) {
                    Some((_, c)) => {
                        *c += 1;
                        *c
                    }
                    None => {
                        nth.push((w.clone(), 1));
                        1
                    }
                };
                format!("{w} {k}")
            } else {
                w
            };
            (who, when, any)
        })
        .collect();
    Some(lines)
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|f| f.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

#[test]
fn plain_wait_matches_the_count_and_its_range() {
    let says = |tail: &str| lock_words(&format!("each UTXO's confirmation + {tail}"));
    for valid in [
        "1 block",
        "1 block (9 to 11 minutes)",
        "65,535 blocks",
        "512 seconds",
        "33,553,920 seconds",
    ] {
        assert!(says(valid).is_some(), "{valid}");
    }
    for bad in [
        "1 blocks",
        "26,280 block",
        "512 seconds (9 to 11 minutes)",
        "1 block (11 to 9 minutes)",
        "1 block (8 to 11 minutes)",
        "65,536 blocks",
        "0 blocks",
        "170141183460469231731687303715884105727 blocks",
    ] {
        assert_eq!(says(bad), None, "{bad}");
    }
}
