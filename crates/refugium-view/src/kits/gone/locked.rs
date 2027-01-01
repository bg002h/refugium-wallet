//! A refuge may contain several epochs and variants. Only a funded member
//! contributes paths, evaluated against its own oldest confirmed deposit.
use super::{BTreeSet, CoinAt, Held, KitsModel, Locked, Opens, Tip, words};
pub(super) fn opening(coins: Option<&Held>, k: usize, tip: Option<Tip>) -> Option<Opens> {
    let tip = tip?;
    let at = crate::dashboard::format::Tip {
        height: tip.blocks as i64,
        time: tip.mediantime as i64,
    };
    let mut wallets = coins?
        .members
        .iter()
        .filter(|m| m.k == k)
        .collect::<Vec<_>>();
    wallets.sort_by_key(|m| (m.e, m.s));
    let mut members = Vec::new();
    for w in wallets {
        let Some(c) = w
            .coins
            .iter()
            .filter(|c| c.confirmations > 0)
            .max_by_key(|c| c.confirmations)
        else {
            continue;
        };
        let wallet = Locked::read(&w.descriptor, &w.label)?;
        members.push((wallet, CoinAt::at(at, c.confirmations, c.before)));
    }
    if members.is_empty() {
        return None;
    }
    Some(Locked::across(members.iter().map(|(w, c)| (w, *c)), at))
}
pub(super) fn append(
    mut line: String,
    model: &KitsModel,
    seats: &BTreeSet<u8>,
    coins: Option<&Held>,
    tip: Option<Tip>,
) -> String {
    for (k, w) in model.wallets().iter().enumerate() {
        if w.taproot
            || w.paths.iter().all(|p| p.seats.is_disjoint(seats))
            || w.paths.iter().any(|p| p.locks.is_empty())
        {
            continue;
        }
        let extra = match opening(coins, k, tip) {
            Some(Opens::Later(when)) => words::LW_62.replace("{when}", &when),
            Some(Opens::Never) => words::LW_62
                .replace("can move", "can ever move")
                .replace(" before {when}", ""),
            _ => continue,
        };
        line += &extra.replace("<w>", &model.read.names[k]);
    }
    line
}
pub(super) fn message(
    mut line: String,
    coins: Option<&[(u64, u64)]>,
    state: Option<Opens>,
) -> String {
    let empty = coins.is_some_and(<[_]>::is_empty);
    if line == words::KP_80 {
        if !empty {
            line += words::LW_65
        }
        return line;
    }
    let more = line.ends_with(words::KP_81_MORE);
    let no_node = line.ends_with(words::KP_82_NO_NODE);
    if more {
        line.truncate(line.len() - words::KP_81_MORE.len() - 1);
    }
    let marker = "Open <w> and choose Refresh the wait. Then make";
    line = line.replace(marker, "Make");
    let Some((start, end)) = line.split_once("Make new wallets without this seed") else {
        return line;
    };
    let mut out = start.to_owned();
    if more {
        out += words::KP_81_MORE;
        out += " ";
    }
    match state {
        Some(Opens::Now) => {
            out += "Make new wallets without this seed";
            out += end;
            out += words::LW_65;
        }
        Some(Opens::Later(when)) => out += &words::LW_61.replace("{when}", &when),
        Some(Opens::Never) => out += "Nobody, you included, can ever move this money.",
        _ if empty => {
            out += "Make new wallets without this seed";
            out += end;
        }
        _ => {
            out += words::LW_63;
            if no_node {
                out += " ";
                out += words::KP_82_NO_NODE;
            }
        }
    }
    out
}
