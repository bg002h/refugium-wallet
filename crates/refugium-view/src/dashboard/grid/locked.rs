//! Keep the drawing's estimates separate from the actual availability of a coin.
use super::{Cell, First, GridWallet, Path, Tag};
use crate::{
    dashboard::format::Tip,
    send::timing,
    wallet::locked::{CoinAt, Locked, Opens},
};
use refugium_words::wallet as w;

pub(super) fn apply(c: &mut Cell, wallets: &[&GridWallet], tip: Tip) {
    let Some(main) = wallets
        .iter()
        .find(|w| w.s == 0)
        .and_then(|w| Locked::read(&w.descriptor, &w.label))
    else {
        return;
    };
    c.wait_has_date = main.wait_has_date();
    c.who = None;
    c.soon_date = None;
    c.at_latest = None;
    let mut hover = vec![w::NO_COINS.to_owned(), main.deposit(tip, false)];
    if let Some(t) = main.calendar() {
        let day = timing::calendar(t);
        c.calendar_reached = tip.time > t as i64;
        if let Some(cal) = &mut c.calendar {
            cal.date = day.clone();
            cal.hp = tip.height + (t as i64 - tip.time) / 600;
        }
        if let Some(r) = &mut c.reading {
            if let crate::wallet::Floor::Calendar(d) = &mut r.floor {
                *d = day.clone();
                c.floor_reached = c.calendar_reached;
            }
            r.calendar_date = Some(day);
        }
    }
    let mut priority = None;
    c.first = None;
    for wallet in wallets {
        let Some(coin) = wallet.coins.iter().max_by_key(|c| c.confirmations) else {
            continue;
        };
        let Some(locked) = Locked::read(&wallet.descriptor, &wallet.label) else {
            continue;
        };
        let at = CoinAt::at(tip, coin.confirmations, coin.before);
        let state = locked.opens(at, tip);
        let placement = locked.projection(at, tip);
        let rank = match state {
            _ if coin.confirmations == 0 => 4,
            Opens::Now => 0,
            Opens::Unread => 1,
            Opens::Later(_) => 2,
            Opens::Never => 3,
        };
        let key = (rank, placement.map_or(i64::MAX, |p| p.0));
        if priority.is_some_and(|prev| prev <= key) {
            continue;
        }
        priority = Some(key);
        let note = locked.note(at, tip);
        hover = vec![if rank == 0 {
            w::LW_04
                .split_inclusive('.')
                .next()
                .unwrap_or_default()
                .into()
        } else {
            note.body
        }];
        c.first = placement
            .filter(|_| rank == 0 || rank == 2)
            .map(|(l, timed, wait)| First {
                l,
                timed,
                slot: wallet.s,
                path: if wait { Path::Wait } else { Path::Date },
                f: (tip.height + l) as u64,
            });
    }
    c.locked_hover = Some(hover);
    c.tag = c.kind.map(|_| {
        if !c.funded {
            Tag::Empty
        } else if priority.is_some_and(|p| p.0 == 0) {
            Tag::OpenNow
        } else {
            Tag::Funded
        }
    });
}
