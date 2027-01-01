//! Render the wallet, dashboard and payment source from the same opening rules.
use super::{CoinAt, Dating, Locked, Opens, Tip, timing, when};
use crate::{
    balance::{
        plain::{PLAIN_SEP, keys_of},
        sbtc,
    },
    dashboard::format,
    wallet::{
        screen::{Note, WalletInput, WalletScreen},
        texts,
    },
};
use refugium_words::wallet as w;

pub(super) fn who(keys: &str) -> String {
    match keys_of(keys) {
        Some((1, 1)) => refugium_words::wallet::ONE_KEY_ALONE.into(),
        Some((m, n)) if m != n => refugium_words::wallet::threshold_keys(m, n),
        Some((n, _)) if n > 1 => refugium_words::wallet::keys_together(n),
        _ => keys.to_owned(),
    }
}

impl CoinAt {
    pub(crate) fn at(tip: Tip, confirmations: u64, before: Option<u64>) -> Self {
        if confirmations == 0 {
            Self::Unconfirmed
        } else {
            Self::Confirmed {
                height: (tip.height as u64)
                    .saturating_add(1)
                    .saturating_sub(confirmations),
                before,
            }
        }
    }
}
impl Locked {
    pub(crate) fn timed_wait(&self) -> bool {
        self.paths
            .iter()
            .any(|p| p.wait.is_some_and(|n| n & timing::TIME_FLAG != 0))
    }
    /// Some path waits after each deposit, and each such path has a block or a date too.
    pub(crate) fn wait_has_date(&self) -> bool {
        let mut waits = self.paths.iter().filter(|p| p.wait.is_some()).peekable();
        waits.peek().is_some() && waits.all(|p| p.block.is_some() || p.time.is_some())
    }
    pub(crate) fn rows(&self, tip: Tip) -> Vec<(String, String)> {
        self.paths
            .iter()
            .map(|p| {
                let mut text = String::new();
                if p.never(tip) {
                    return (p.who.clone(), "never".into());
                }
                if let Some(h) = p.block {
                    text = if h <= tip.height {
                        format!("since {}", format::block(h))
                    } else {
                        format!("from {}", when(h, Dating::Live(tip)))
                    };
                }
                if let Some(t) = p.time {
                    let pre = if tip.time > t as i64 { "since" } else { "from" };
                    text = format!("{pre} {}", timing::calendar(t));
                }
                if let Some(n) = p.wait {
                    if !text.is_empty() {
                        text += refugium_words::wallet::DISPLAY_AND_AT_LEAST;
                    }
                    text += &timing::wait_text(n);
                    text += " after each deposit confirms";
                }
                (p.who.clone(), text)
            })
            .collect()
    }
    pub(crate) fn plain(&self, tip: Tip) -> String {
        self.rows(tip)
            .into_iter()
            .map(|(who, when)| format!("{who}: {when}"))
            .collect::<Vec<_>>()
            .join(PLAIN_SEP)
    }
    pub(crate) fn note(&self, at: CoinAt, tip: Tip) -> Note {
        let state = self.opens(at, tip);
        Note {
            heading: None,
            solid: state == Opens::Never,
            body: match state {
                Opens::Never => w::LW_02.into(),
                Opens::Now if matches!(at, CoinAt::Unconfirmed) => self.deposit(tip, false),
                Opens::Now => w::LW_04.into(),
                Opens::Unread => refugium_words::send::MISSING_TIMES.into(),
                Opens::Later(when) => w::LW_01.replace("{when}", &when),
            },
        }
    }
    pub(crate) fn calendar(&self) -> Option<u64> {
        self.paths.iter().filter_map(|p| p.time).min()
    }
    pub(crate) fn apply(
        &self,
        s: &mut WalletScreen,
        input: &WalletInput<'_>,
        tip: Tip,
        is_wait: bool,
    ) {
        let mut coins = input.coins.to_vec();
        coins.sort_by_key(|c| c.confirmations);
        let at = |c: &super::super::Coin| CoinAt::at(tip, c.confirmations, c.before);
        s.note = coins.last().map(|c| self.note(at(c), tip));
        s.card.clear();
        if coins.is_empty() {
            s.card.push(texts::NO_COINS.into());
        }
        s.who_lead.clear();
        s.who = self.rows(tip);
        s.plain = Some(self.plain(tip));
        s.deposits.clear();
        if is_wait && input.kind.is_some() {
            s.deposits.push(self.deposit(tip, false));
        }
        let block = self.paths.iter().filter_map(|p| p.block).min();
        let date = self.calendar();
        if !is_wait {
            let arrived = usize::from(block.is_some_and(|h| h <= tip.height))
                + usize::from(date.is_some_and(|t| tip.time > t as i64));
            s.tile_state = match (block.is_some() && date.is_some(), arrived) {
                (true, 0) => w::LW_09,
                (true, 1) => w::LW_14,
                (true, _) => w::LW_15,
                (false, 0) => w::LW_07,
                _ => w::LW_08,
            }
            .into();
            if let Some(t) = date {
                let day = timing::calendar(t);
                s.tile_caption = if let Some(h) = block {
                    texts::caption_both(&format::when_about(h, Dating::Live(tip)), &day)
                } else {
                    day
                };
            }
        }
        s.rows.clear();
        for (c, a) in coins.iter().zip(&mut s.activity) {
            let amount = sbtc(c.sats);
            let mut row = amount.clone();
            a.opens_hover.clear();
            a.opens = if c.confirmations == 0 {
                row = texts::row_unconfirmed(&amount);
                String::new()
            } else {
                match self.opens(at(c), tip) {
                    Opens::Now => {
                        row = w::LW_06.replace("{amount}", &amount);
                        texts::ACTIVITY_OPEN.into()
                    }
                    Opens::Later(when) => {
                        row = w::LW_05
                            .replace("{amount}", &amount)
                            .replace("{when}", &when);
                        when
                    }
                    Opens::Unread => String::new(),
                    Opens::Never => "never".into(),
                }
            };
            if is_wait {
                s.rows.push(row);
            }
        }
        let mut order = (0..coins.len()).collect::<Vec<_>>();
        order.sort_by_key(|&i| std::cmp::Reverse(coins[i].confirmations));
        for (lane, i) in s.lanes.iter_mut().zip(order) {
            lane.near = false;
            lane.note.clone_from(&s.rows[i]);
            lane.bar &= lane.note != lane.amount;
        }
    }
}

impl Locked {
    // Projection is for drawing only. Readiness is always decided by opens().
    pub(crate) fn projection(&self, at: CoinAt, tip: Tip) -> Option<(i64, Option<u64>, bool)> {
        self.paths
            .iter()
            .filter(|p| !p.never(tip))
            .filter_map(|p| {
                let m = p.missing(at, tip)?;
                let blocks = (m.block as i64 - tip.height).max(0);
                let timed = (m.day > 0).then_some(m.day);
                let time = timed.map_or(0, |t| ((t as i64 - tip.time + 599) / 600).max(1));
                Some((
                    blocks.max(time),
                    timed.filter(|_| time >= blocks),
                    p.wait.is_some(),
                ))
            })
            .min_by_key(|a| a.0)
    }
}
