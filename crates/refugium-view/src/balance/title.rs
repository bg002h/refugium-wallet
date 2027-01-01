//! The title line of a Balance row and a Send From item (UI spec §12.2 and
//! §12.3, erratum D24-E38; `agent-reports/architect-title-line-texts.md` §1 to §5
//! and `architect-title-line-s1.md` §1): "<REFUGE> · <epoch>". The refuge part is
//! the refuge's name from the setup's kit notes, else its shape in words.

use mr_codec::eval::Evaluator;
use mr_codec::paths::{LockKind, Quorum};

use crate::dashboard::format::{epoch_a11y, epoch_title};

/// Between the refuge part and the epoch part.
pub const TITLE_SEP: &str = " · ";
/// A lone key on the lead path.
pub const LEAD_ONE: &str = "Owner";
/// A lead path with no key.
pub const NO_KEY: &str = refugium_words::balance::NO_KEY_2;
/// A later one-key path whose holder is known to be an heir (roles known).
pub const HEIR: &str = "heir";
/// A later one-key path whose holder is not known: an heir or the creator's
/// emergency key.
pub const ONE_KEY: &str = refugium_words::balance::HEIR_OR_EMERGENCY_KEY;
/// A later path with no key.
pub const NO_KEY_PATH: &str = refugium_words::balance::NO_KEY_PATH;
/// The counts spelled in words, by number (a count above nine is digits).
pub const COUNT_WORDS: [&str; 10] = [
    "", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
];

fn count(n: usize) -> String {
    match COUNT_WORDS.get(n) {
        Some(w) if !w.is_empty() => (*w).to_owned(),
        _ => n.to_string(),
    }
}

/// How long a wait is, in seconds (blocks at 540 s, 512-s units at 512 s).
fn wait_seconds(kind: LockKind, value: i64) -> i128 {
    match kind {
        LockKind::Blocks => i128::from(value) * 540,
        _ => i128::from(value) * 512,
    }
}

/// A multi-key path of `keys` keys: "<m>-of-<keys>" when the number needed is
/// known, else only its number of keys.
fn of_keys(keys: usize, m: Option<usize>) -> String {
    match m {
        Some(m) => format!("{m}-of-{keys}"),
        None => refugium_words::balance::keys_2(keys),
    }
}

fn who(keys: usize, m: Option<usize>) -> String {
    if keys == 1 {
        LEAD_ONE.to_owned()
    } else {
        of_keys(keys, m)
    }
}

/// A refuge's shape in words, from its slot 0, epoch 0 key sets (waits do not
/// move with epochs): the lead path, then each multi-key path, each keyless
/// path and last the one-key paths, "heir" / "<two> heirs" when `roles_known`
/// (a preset-made setup: the one-key paths are heirs'), else "heir or
/// emergency key" / "<two> heirs or emergency keys". Empty when the evaluator
/// cannot list the paths.
pub fn shape_words(ev: &Evaluator, roles_known: bool) -> String {
    let Ok(paths) = ev.member_key_sets(0, 0) else {
        return String::new();
    };
    // No role can be inferred from path order when every path starts
    // closed. Base this on the original shape, independent of today's tip.
    if !roles_known
        && !paths.is_empty()
        && paths.iter().all(|(p, _)| !p.locks.is_empty())
        && ev.member(0, 0).is_ok_and(|m| m.script.starts_with("wsh("))
    {
        return refugium_words::wallet::locked_title(&count(paths.len()));
    }
    let mut lead = String::new();
    let mut one_key = 0usize;
    let mut multi: Vec<String> = Vec::new();
    let mut keyless: Vec<String> = Vec::new();
    for (i, (p, q)) in paths.iter().enumerate() {
        let n = p.keys.len();
        let m = match q {
            Quorum::Sets(s) => Some(s.iter().map(|x| x.len()).min().unwrap_or(n)),
            // No seat is in two groups or also in `mand`: mr refuses a repeated `@j`.
            Quorum::Groups { mand, groups } => {
                Some(mand.len() + groups.iter().map(|(k, _)| k).sum::<usize>())
            }
            // Past the cap with no k-of form: the number needed is not known.
            Quorum::Over => None,
        };
        if i == 0 {
            lead = if n == 0 { NO_KEY.to_owned() } else { who(n, m) };
            if let Some(l) = p
                .locks
                .iter()
                .filter(|l| matches!(l.kind, LockKind::Blocks | LockKind::Seconds))
                .max_by_key(|l| wait_seconds(l.kind, l.value))
            {
                let wait = match l.kind {
                    LockKind::Blocks => mr_codec::hot::blocks_wait_text(i128::from(l.value)),
                    _ => mr_codec::hot::days_text(wait_seconds(l.kind, l.value)),
                };
                lead.push_str(&refugium_words::balance::wait_2(&wait));
            }
        } else if n == 1 {
            one_key += 1;
        } else if n == 0 {
            keyless.push(NO_KEY_PATH.to_owned());
        } else {
            multi.push(of_keys(n, m));
        }
    }
    let mut rest = multi;
    rest.extend(keyless);
    if one_key == 1 {
        rest.push(if roles_known { HEIR } else { ONE_KEY }.to_owned());
    } else if one_key > 1 {
        rest.push(format!(
            "{} heirs{}",
            count(one_key),
            if roles_known {
                ""
            } else {
                refugium_words::balance::OR_EMERGENCY_KEYS
            }
        ));
    }
    match rest.as_slice() {
        [] => lead,
        [one] => format!("{lead} and {one}"),
        [init @ .., last] => format!("{lead}, {} and {last}", init.join(", ")),
    }
}

/// Each refuge's part of the title, in shape order: its name when it has one,
/// else its words; an equal part after the first takes " 2", " 3", … (the
/// first number no other refuge part holds). An empty part stays empty (no
/// title line).
pub fn refuge_titles(names: &[Option<String>], words: &[String]) -> Vec<String> {
    let base: Vec<String> = words
        .iter()
        .enumerate()
        .map(|(k, w)| names.get(k).cloned().flatten().unwrap_or_else(|| w.clone()))
        .collect();
    let mut taken: Vec<String> = Vec::new();
    let mut out: Vec<String> = Vec::new();
    for b in &base {
        if b.is_empty() || !taken.contains(b) {
            taken.push(b.clone());
            out.push(b.clone());
            continue;
        }
        let n = (2u32..)
            .find(|n| {
                let t = format!("{b} {n}");
                !base.contains(&t) && !taken.contains(&t)
            })
            .unwrap_or(2);
        let t = format!("{b} {n}");
        taken.push(t.clone());
        out.push(t);
    }
    out
}

/// The refuge names in a setup's kit notes: lines `refuge <k> "<name>" (shape
/// …`, the first per k, for k below `shapes`.
pub fn kit_note_names(kit_notes: &str, shapes: usize) -> Vec<Option<String>> {
    let mut out: Vec<Option<String>> = vec![None; shapes];
    let mut seen = vec![false; shapes];
    for line in kit_notes.lines() {
        let Some(rest) = line.trim().strip_prefix("refuge ") else {
            continue;
        };
        let Some((k, rest)) = rest.split_once(' ') else {
            continue;
        };
        let Ok(k) = k.parse::<usize>() else {
            continue;
        };
        if k >= shapes || seen[k] {
            continue;
        }
        seen[k] = true;
        if let Some(named) = rest.strip_prefix('"')
            && let Some(at) = named.rfind("\" (shape ")
        {
            out[k] = Some(named[..at].to_owned());
        }
    }
    out
}

/// The (epoch, slot) of a label that begins `member (e, s) `.
pub fn member_of(label: &str) -> Option<(u64, usize)> {
    let rest = label.strip_prefix("member (")?;
    let (inner, _) = rest.split_once(") ")?;
    let (e, s) = inner.split_once(", ")?;
    Some((e.parse().ok()?, s.parse().ok()?))
}

/// The number k of the label's last part, `shape k (id ...)`.
pub(crate) fn shape_of(label: &str) -> Option<usize> {
    let part = label.rsplit("; ").next()?;
    part.strip_prefix("shape ")?.split(' ').next()?.parse().ok()
}

/// The title as shown: the refuge part in capitals, then the epoch as §5.4
/// writes it ("Origin", "Epoch II").
pub fn title_line(refuge: &str, epoch: u64) -> String {
    format!("{}{TITLE_SEP}{}", refuge.to_uppercase(), epoch_title(epoch))
}

/// The title as spoken: the refuge part as it is, then the epoch's accessible
/// name ("Origin epoch", "Epoch 2").
pub fn title_spoken(refuge: &str, epoch: u64) -> String {
    format!("{refuge}, {}", epoch_a11y(epoch))
}

/// The shown and spoken title of the member whose receive label is `label`,
/// when `refuges` (by shape) and the label name its refuge and epoch.
pub(crate) fn title_of(refuges: &[String], label: &str) -> Option<(String, String)> {
    let (epoch, _) = member_of(label)?;
    let refuge = refuges.get(shape_of(label)?)?;
    (!refuge.is_empty()).then(|| (title_line(refuge, epoch), title_spoken(refuge, epoch)))
}

/// Each shape's words on a card, `None` when `card` cannot be read. Runs on a
/// thread with the codec's stack.
pub(crate) fn card_words(card: &[String], roles_known: bool) -> Option<Vec<String>> {
    let card = card.to_vec();
    std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(move || {
            // The card's shapes only: its network is not what the title line shows.
            let c = mr_codec::app::common::read_card_any_network(
                &card,
                crate::restore::session_network(),
            )
            .ok()?;
            (0..c.shape_count())
                .map(|k| {
                    let s = c.shape(k).ok()?;
                    Some(shape_words(s.evaluator(), roles_known))
                })
                .collect()
        })
        .ok()?
        .join()
        .ok()?
}

#[cfg(test)]
mod tests {
    use super::title_of;

    #[test]
    fn title_of_takes_the_refuge_of_the_labels_shape() {
        let refuges = ["First".to_owned(), "Second".to_owned()];
        let label = "member (1, 0) [card 7cd98b1f]: chain 0, change chain 1; shape 1 (id 99aa00bb)";
        assert_eq!(
            title_of(&refuges, label),
            Some(("SECOND · Epoch I".to_owned(), "Second, Epoch 1".to_owned()))
        );
        // A label of a shape the card does not list, and a nameless refuge, show no title.
        let beyond =
            "member (1, 0) [card 7cd98b1f]: chain 0, change chain 1; shape 2 (id 99aa00bb)";
        assert_eq!(title_of(&refuges, beyond), None);
        assert_eq!(
            title_of(
                &[String::new()],
                label.replace("shape 1", "shape 0").as_str()
            ),
            None
        );
    }
}
