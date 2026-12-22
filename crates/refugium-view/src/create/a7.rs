//! MOH A7 (spec 3.1): the instruction line over step 5's launched page, by the route today's
//! page took. Today's lines stay behind it as the More text.

use super::texts::{W2_SI_02, W2_SI_03, W2_SI_04, W2_SI_05, W2_SI_08};

/// A7's instruction for one route.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct A7 {
    /// The instruction line.
    pub line: &'static str,
    /// The line under it, on the copy route only.
    pub shows: Option<&'static str>,
    /// The read button shows now (the copy route): the holder picks the result file.
    pub read_button: bool,
}

/// W2-SI-02, the sitting opened in a terminal on this computer.
pub const A7_TERMINAL: &str = refugium_words::create::A7_TERMINAL;
/// W2-SI-03 and W2-SI-04, a command to run in a terminal on this computer.
pub const A7_COMMAND: &str = refugium_words::create::A7_COMMAND;
/// W2-SI-05 and W2-SI-08, no terminal here.
pub const A7_COPY: &str = refugium_words::create::A7_COPY;
/// The line under A7's copy route.
pub const A7_COPY_SHOWS: &str = refugium_words::create::A7_COPY_SHOWS;

/// The instruction for the page whose first line today is `first`, or `None` for a line that is
/// none of the sitting's start lines.
#[must_use]
pub fn instruction(first: &str) -> Option<A7> {
    let head = |t: &str| first.starts_with(t.split('<').next().unwrap_or(t));
    if first == W2_SI_02 {
        Some(A7 {
            line: A7_TERMINAL,
            shows: None,
            read_button: false,
        })
    } else if head(W2_SI_03) || first == W2_SI_04 {
        Some(A7 {
            line: A7_COMMAND,
            shows: None,
            read_button: false,
        })
    } else if first.starts_with(W2_SI_05.split("<id>").next().unwrap_or(W2_SI_05))
        || first.starts_with(W2_SI_08.split("<id>").next().unwrap_or(W2_SI_08))
    {
        Some(A7 {
            line: A7_COPY,
            shows: Some(A7_COPY_SHOWS),
            read_button: true,
        })
    } else {
        None
    }
}
