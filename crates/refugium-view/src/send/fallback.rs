//! SP-10's change fallback: the amber block Send shows when d(k) is none (T-SD-09 to T-SD-21,
//! the sentence T-AC-22 to T-AC-24, the tick boxes T-AC-28, T-AC-38 and T-AC-42). Pure.

/// The kind of epoch e when d(k) is none (SP-10): open, or inside the lead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FallbackKind {
    /// o(k) is none, refused, or above e.
    Open,
    /// o(k) is at most e.
    InsideLead,
}

/// What the holder acknowledges before Build goes on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ack {
    /// Nothing (a floor wallet: T-SD-20 and T-SD-21 carry no sentence or tick).
    Nothing,
    /// The typed sentence T-AC-22.
    Sentence,
    /// One tick box with this label.
    Tick(String),
}

/// The block's texts: the heading T-SD-09, the body lines (T-SD-10, then the case's text), and
/// what is acknowledged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FallbackText {
    /// T-SD-09.
    pub heading: String,
    /// T-SD-10, then T-SD-11, T-SD-12 or T-SD-16 to T-SD-21 (none when the label has no date).
    pub lines: Vec<String>,
    /// The acknowledgement.
    pub ack: Ack,
}

/// The block of refuge `refuge`'s wallet (k, `e`) with receive `label`, for `kind`, at the tip
/// (`blocks`, `mediantime`).
pub fn fallback_text(
    refuge: &str,
    e: u64,
    label: &str,
    kind: FallbackKind,
    blocks: u64,
    mediantime: u64,
) -> FallbackText {
    let _ = (refuge, e, label, kind, blocks, mediantime);
    FallbackText {
        heading: String::new(),
        lines: Vec::new(),
        ack: Ack::Nothing,
    }
}
