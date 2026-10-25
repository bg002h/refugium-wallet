//! Step 5's kit cards (UI §8.3 "What step 5 shows", "Reading a kit", "A kit
//! card" [D24-E28]; PROVISIONAL P-17; D24-E34 (2), (4)).

/// What step 5 reads mr's plate lines with: the rows and the seats.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KitContext {
    /// (token, row title), one per row with a role.
    pub titles: Vec<(String, String)>,
    /// The seats' names, in seat order.
    pub seat_names: Vec<String>,
    /// The seats' letters, in seat order.
    pub seat_letters: Vec<Option<char>>,
}

/// The kits as step 5 shows them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Kits {
    /// "Plates to engrave: <total>", when every kit reads so and mr's total
    /// line is there.
    pub total: Option<String>,
    /// One card per kit, in mr's order.
    pub cards: Vec<KitCard>,
    /// The plate lines that belong to no kit card, in mr's order.
    pub other_lines: Vec<String>,
}

/// One kit card.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KitCard {
    /// The kit's token.
    pub token: String,
    /// "<row title>'s kit", or "Kit" for a plain card.
    pub title: String,
    /// "<n> plates", or "1 plate".
    pub plates: String,
    /// "<role> · <token> in mr's text".
    pub role_line: String,
    /// The plate tiles: the card, the seeds, the keys, in mr's order.
    pub tiles: Vec<Tile>,
    /// The kit is sealed (the bag).
    pub sealed: bool,
    /// "The card and this heir's key plates are in <…>'s kit.".
    pub no_card_line: Option<String>,
    /// "<n> plates: …".
    pub count_line: String,
    /// The kit's lines, then the later lines that belong to it.
    pub notes: Vec<String>,
    /// Drawn as a plain "Kit" card.
    pub plain: bool,
    /// The accessible description (D24-E34 (4)); empty on a plain card.
    pub spoken: String,
}

/// One plate tile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tile {
    /// Its kind.
    pub kind: TileKind,
    /// Its mark: "◊", the seed's letter, or the seat's seed letter.
    pub mark: String,
}

/// A tile's kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileKind {
    /// The card (MR1).
    Card,
    /// A seed plate (MS1).
    Seed,
    /// A key plate (MK1).
    Key,
}

/// Read mr's plate lines (§8.3 "Reading a kit").
pub fn read(_plate_lines: &[String], _ctx: &KitContext) -> Kits {
    Kits::default()
}
