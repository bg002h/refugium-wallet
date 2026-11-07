//! Build my own's step 4 page text (S5-1, S5-2): the intro, the four section
//! headings and the order explanation.

/// The explanation (S5-2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Explanation {
    /// The three paragraphs.
    pub paragraphs: [&'static str; 3],
    /// One line per refuge that has a path, in plane order.
    pub refuges: Vec<String>,
    /// The closing paragraph.
    pub closing: &'static str,
}

/// Step 4's page parts (S5-1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step4Page {
    /// The text under the step's title.
    pub intro: &'static str,
    /// The four section headings, in order.
    pub headings: [&'static str; 4],
    /// The explanation under the first heading.
    pub explanation: Explanation,
}
