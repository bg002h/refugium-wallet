//! MOH code 1 of the wallet restore page: `wallet birth: <chain> <height>
//! <YYYY-MM-DD> <wallet name>`, or `wallet birth: <chain> unknown yet <wallet name>`.

const PREFIX: &str = "wallet birth: ";
const CHAINS: [&str; 4] = ["main", "signet", "testnet4", "regtest"];

/// What code 1 says about the birth.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Birth {
    /// A height and the UTC date of its median time.
    Known {
        /// The block height.
        height: u64,
        /// The year.
        year: u16,
        /// The month, 1 to 12.
        month: u8,
        /// The day of the month.
        day: u8,
    },
    /// `unknown yet`.
    Unknown,
}

/// Code 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BirthCode {
    /// Core's chain name (`main`, `signet`, `testnet4`, `regtest`).
    pub chain: String,
    /// The birth.
    pub birth: Birth,
    /// The wallet name, the rest of the line.
    pub name: String,
}

/// Why a line is not a code 1 for this chain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BirthError {
    /// Not a code 1.
    Unreadable,
    /// A code 1 for another chain (the code's chain).
    OtherChain(String),
}

fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

fn leap(y: u16) -> bool {
    (y.is_multiple_of(4) && !y.is_multiple_of(100)) || y.is_multiple_of(400)
}

fn date(s: &str) -> Option<(u16, u8, u8)> {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return None;
    }
    let (y, m, d) = (&s[..4], &s[5..7], &s[8..]);
    if !(digits(y) && digits(m) && digits(d)) {
        return None;
    }
    let (y, m, d): (u16, u8, u8) = (y.parse().ok()?, m.parse().ok()?, d.parse().ok()?);
    let days = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap(y) => 29,
        2 => 28,
        _ => return None,
    };
    (1..=days).contains(&d).then_some((y, m, d))
}

#[test]
fn leap_century_dates() {
    assert_eq!(date("2000-02-29"), Some((2000, 2, 29)));
    assert_eq!(date("2100-02-29"), None);
    assert_eq!(date("2100-02-28"), Some((2100, 2, 28)));
}

impl BirthCode {
    /// The line.
    pub fn write(&self) -> String {
        match &self.birth {
            Birth::Known {
                height,
                year,
                month,
                day,
            } => format!(
                "{PREFIX}{} {height} {year:04}-{month:02}-{day:02} {}",
                self.chain, self.name
            ),
            Birth::Unknown => format!("{PREFIX}{} unknown yet {}", self.chain, self.name),
        }
    }

    /// Read a line as the code 1 of `chain`'s session.
    pub fn parse(line: &str, chain: &str) -> Result<BirthCode, BirthError> {
        let rest = line.strip_prefix(PREFIX).ok_or(BirthError::Unreadable)?;
        let (code_chain, rest) = rest.split_once(' ').ok_or(BirthError::Unreadable)?;
        if !CHAINS.contains(&code_chain) {
            return Err(BirthError::Unreadable);
        }
        let (birth, name) = if let Some(name) = rest.strip_prefix("unknown yet ") {
            (Birth::Unknown, name)
        } else {
            let (height, rest) = rest.split_once(' ').ok_or(BirthError::Unreadable)?;
            let (day, name) = rest.split_once(' ').ok_or(BirthError::Unreadable)?;
            let height = digits(height)
                .then(|| height.parse().ok())
                .flatten()
                .ok_or(BirthError::Unreadable)?;
            let (year, month, day) = date(day).ok_or(BirthError::Unreadable)?;
            (
                Birth::Known {
                    height,
                    year,
                    month,
                    day,
                },
                name,
            )
        };
        if name.is_empty() || name.chars().any(char::is_control) {
            return Err(BirthError::Unreadable);
        }
        if code_chain != chain {
            return Err(BirthError::OtherChain(code_chain.to_owned()));
        }
        Ok(BirthCode {
            chain: code_chain.to_owned(),
            birth,
            name: name.to_owned(),
        })
    }
}
