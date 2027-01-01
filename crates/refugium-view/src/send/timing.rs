//! Calendar and relative time displayed for the person who will spend.
//! The raw lock values, rather than the rounded dates, go on the transaction.

pub(crate) const TIME_FLAG: u32 = 1 << 22;
pub(crate) const TIME_THRESHOLD: u32 = 500_000_000;

pub(crate) fn midnight(t: u64) -> u64 {
    t.div_ceil(86_400).saturating_mul(86_400)
}
pub(crate) fn calendar(t: u64) -> String {
    chrono::DateTime::from_timestamp(i64::try_from(midnight(t)).unwrap_or(i64::MAX), 0)
        // not words: Calendar format pattern for the timing formatter.
        .map(|t| t.format("%-d %B %Y").to_string())
        .unwrap_or_default()
}
pub(crate) fn reached(lock: u32, height: u64, median: u64) -> bool {
    if lock < TIME_THRESHOLD {
        height >= u64::from(lock)
    } else {
        median > midnight(u64::from(lock))
    }
}
pub(crate) fn days(units: u32) -> u64 {
    (u64::from(units) * 512)
        .saturating_sub(511)
        .div_ceil(86_400)
}
pub(crate) fn wait_text(sequence: u32) -> String {
    if sequence & TIME_FLAG == 0 {
        return crate::dashboard::format::wait_text(sequence);
    }
    let n = days(sequence & 0xffff);
    super::texts::about_days(n)
}

pub(crate) type Times = std::collections::BTreeMap<u64, Option<(String, u64)>>;

pub(crate) fn opens_at(times: &Times, tip: u64, confirmations: u64, sequence: u32) -> Option<u64> {
    if confirmations == 0 {
        return None;
    }
    let at = tip.checked_sub(confirmations)?;
    let (_, start) = times.get(&at)?.as_ref()?;
    start.checked_add(u64::from(sequence & 0xffff) * 512)
}

pub(crate) fn lock_label(lock: u32) -> String {
    if lock < TIME_THRESHOLD {
        crate::dashboard::format::block(i64::from(lock))
    } else {
        calendar(u64::from(lock))
    }
}
pub(crate) fn when(lock: u32, height: u64, median: u64) -> String {
    if lock < TIME_THRESHOLD {
        super::rest::when_at(u64::from(lock), height, median)
    } else {
        calendar(u64::from(lock))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pw_wait_words() {
        for (u, label) in [
            (1, "about 1 day"),
            (59907, "about 355 days"),
            (60000, "about 356 days"),
            (65475, "about 388 days"),
        ] {
            assert_eq!(wait_text(TIME_FLAG | u), label);
        }
    }
    #[test]
    fn pw_every_create_day_comes_back() {
        for d in 1..=388 {
            let sequence = crate::create::menu::path::older_for_days(d);
            assert_eq!(days(sequence & 0xffff), u64::from(d));
        }
    }
    #[test]
    fn pw_calendar_day() {
        assert_eq!(calendar(2_000_000_000), "19 May 2033");
        assert_eq!(calendar(1_955_836_800), "24 December 2031");
    }
    #[test]
    fn pw_calendar_has_come() {
        for median in [2_000_000_001, 2_000_073_600, 2_000_073_601] {
            assert_eq!(reached(2_000_000_000, 0, median), median > 2_000_073_600);
        }
        assert!(!reached(300, 299, 2_000_073_601));
        assert!(reached(300, 300, 0));
    }
}
