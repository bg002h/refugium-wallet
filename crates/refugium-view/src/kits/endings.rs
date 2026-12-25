//! The six-character check (spec 6.3), over every kit of this Refugium.

use refugium_words::kits as words;

use super::people::{KitCard, codes};

/// What a typed ending is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ending {
    /// Fewer than 6 characters; no search was made (KP-41a).
    Short(usize),
    /// A character no code holds (KP-41).
    Never(char),
    /// One code of this kit, not yet ticked: its place in the kit's list (KP-40).
    Found(usize),
    /// Ticked already (KP-42).
    Ticked(usize),
    /// Only in another person's kit: this person's own key (KP-43).
    OwnKey,
    /// No plate ends like this (KP-44).
    None,
    /// Two different codes of this kit end like this (KP-45); `whole`: 10 characters were not
    /// enough.
    Two {
        /// Ask for the whole line.
        whole: bool,
    },
}

/// Look `typed` up: `kits[person]` and every other kit. `ticks` are the person's.
pub fn find(kits: &[Vec<KitCard>], person: usize, ticks: &[bool], typed: &str) -> Ending {
    let ending: String = typed
        .chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect();
    // The `1` of a whole code's `mk1` or `mr1` start is the only one a code holds.
    let body = ending
        .strip_prefix("mk1")
        .or_else(|| ending.strip_prefix("mr1"))
        .unwrap_or(&ending);
    if let Some(c) = body
        .chars()
        .find(|c| !c.is_ascii_alphanumeric() || matches!(c, '1' | 'b' | 'i' | 'o'))
    {
        return Ending::Never(c);
    }
    let n = ending.chars().count();
    if n < 6 {
        return Ending::Short(n);
    }
    let own = kits.get(person).map(|k| codes(k)).unwrap_or_default();
    let hits: Vec<usize> = (0..own.len())
        .filter(|&i| own.get(i).is_some_and(|c| c.ends_with(&ending)))
        .collect();
    let Some(&first) = hits.first() else {
        let elsewhere = kits
            .iter()
            .any(|k| codes(k).iter().any(|c| c.ends_with(&ending)));
        return if elsewhere {
            Ending::OwnKey
        } else {
            Ending::None
        };
    };
    if hits.iter().any(|&i| own.get(i) != own.get(first)) {
        return Ending::Two { whole: n >= 10 };
    }
    match hits.iter().find(|&&i| ticks.get(i) != Some(&true)) {
        Some(&i) => Ending::Found(i),
        None => Ending::Ticked(first),
    }
}

impl Ending {
    /// The text of an ending that ticks nothing; `name` is the person's. `None` for a found code
    /// (KP-40 names the card, which the page fills in).
    pub fn text(&self, name: &str) -> Option<String> {
        Some(match self {
            Ending::Short(n) => words::KP_41A.replace("<n>", &n.to_string()),
            Ending::Never(c) => words::KP_41.replace("<character>", &c.to_string()),
            Ending::Found(_) => return None,
            Ending::Ticked(_) => words::KP_42.to_owned(),
            Ending::OwnKey => words::KP_43.replace("<name>", name),
            Ending::None => words::KP_44.to_owned(),
            Ending::Two { whole: true } => words::KP_45_WHOLE.to_owned(),
            Ending::Two { whole: false } => {
                words::KP_45.replace("<10 characters, or the whole code>", words::CHARACTERS_10)
            }
        })
    }
}

#[test]
fn ambiguous_endings_ask_for_ten_or_for_the_whole_code() {
    for (whole, expected) in [
        (
            false,
            "Two plates end like this. Type the last 10 characters.",
        ),
        (true, "Two plates end like this. Type the whole code."),
    ] {
        assert_eq!(Ending::Two { whole }.text("").as_deref(), Some(expected));
    }
}
