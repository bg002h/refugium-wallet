//! Step 5's kit cards (UI §8.3 "What step 5 shows", "Reading a kit", "A kit
//! card" [D24-E28]; PROVISIONAL P-17; D24-E34 (2), (4)).

use super::Disclosure;
use super::texts::{
    CARD_MARK, KIT_PLAIN_TITLE, KIT_ROLE_LINE, KIT_TITLE, KIT_TITLE_WITH_ROLE, NO_CARD_LINE,
    NO_CARD_LINE_EXECUTOR_KIT, PLATES_TO_ENGRAVE, SEALED_TAG,
};
use crate::wizard::texts::fill;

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
    /// mr's header word for the kit's role: `creator`, `co-signer`, `heir` or
    /// `helper` (set on a plain card too).
    pub role: String,
    /// Two or more kit headers name this token (plain or not).
    pub multi: bool,
    /// The Creator's emergency-key line (S6-4), on the Creator's card only; the model
    /// sets it. It is in `spoken`, after the count line, when set.
    pub emergency_line: Option<String>,
    /// The accessible description (D24-E34 (4)); empty on a plain card.
    pub spoken: String,
    /// The seat of each key tile, in tile order: the seats of the kit's `mk1 plates:` line.
    pub key_seats: Vec<usize>,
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

impl KitCard {
    /// This kit's notes disclosure: its token and mr's role word. The only
    /// place the key is built.
    pub fn notes_disclosure(&self) -> Disclosure {
        Disclosure::KitNotes(self.token.clone(), self.role.clone())
    }
}

/// A kit's header line, `kit <token> (<role>):`: its token and role.
fn header(line: &str) -> Option<(&str, &str)> {
    let rest = line.strip_prefix("kit ")?.strip_suffix("):")?;
    let (token, role) = rest.split_once(" (")?;
    let ok_token = !token.is_empty() && token.chars().all(|c| c.is_ascii_alphanumeric());
    (ok_token && ["creator", "co-signer", "heir", "helper"].contains(&role))
        .then_some((token, role))
}

/// mr's kit blocks in `lines`, in order: each kit's header line `kit <token> (<role>):` and the
/// lines after it that start with two spaces. The k-th block is the k-th card of [`read`].
pub fn kit_blocks(lines: &[String]) -> Vec<Vec<String>> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if header(&lines[i]).is_some() {
            let mut block = vec![lines[i].clone()];
            i += 1;
            while i < lines.len() && lines[i].starts_with("  ") {
                block.push(lines[i].clone());
                i += 1;
            }
            out.push(block);
        } else {
            i += 1;
        }
    }
    out
}

/// The role line's role: mr's `helper` is Executor.
fn role_label(role: &str) -> &'static str {
    match role {
        "creator" => refugium_words::create::CREATOR,
        "co-signer" => "Co-signer",
        "heir" => "Heir",
        _ => refugium_words::create::EXECUTOR,
    }
}

/// `  ms1 plates: none` or `  ms1 plates: seed <L>[, seed <L>…]`: the seeds.
fn ms1(lines: &[String]) -> Option<Vec<String>> {
    let rest = lines
        .iter()
        .find_map(|l| l.strip_prefix("  ms1 plates: "))?;
    if rest == "none" {
        return Some(Vec::new());
    }
    // `hot child <w>/<i> of seed <L>` is the phone wallet seed's plate (E6-3 item 1): it makes
    // no tile, so it is read and dropped.
    let seeds: Option<Vec<Option<String>>> = rest
        .split(", ")
        .map(|p| {
            if hot_child(p) {
                return Some(None);
            }
            p.strip_prefix("seed ")
                .filter(|l| !l.is_empty() && l.chars().all(|c| c.is_ascii_alphanumeric()))
                .map(|l| Some(l.to_owned()))
        })
        .collect();
    Some(seeds?.into_iter().flatten().collect())
}

/// `hot child <w>/<i> of seed <L>`: mr's entry for the phone wallet seed's plate.
fn hot_child(entry: &str) -> bool {
    let Some(rest) = entry.strip_prefix("hot child ") else {
        return false;
    };
    let Some((place, parent)) = rest.split_once(" of seed ") else {
        return false;
    };
    let digits = |x: &str| !x.is_empty() && x.chars().all(|c| c.is_ascii_digit());
    place
        .split_once('/')
        .is_some_and(|(w, i)| digits(w) && digits(i))
        && !parent.is_empty()
        && parent.chars().all(|c| c.is_ascii_alphanumeric())
}

/// `  mk1 plates: none`, `seat @<j>` or `seats @<j>[, @<j>…]`: the seats.
fn mk1(lines: &[String]) -> Option<Vec<usize>> {
    let rest = lines
        .iter()
        .find_map(|l| l.strip_prefix("  mk1 plates: "))?;
    if rest == "none" {
        return Some(Vec::new());
    }
    let list = if let Some(one) = rest.strip_prefix("seat ") {
        vec![one]
    } else {
        let many = rest.strip_prefix("seats ")?;
        many.split(", ").collect()
    };
    list.into_iter()
        .map(|p| p.strip_prefix('@').and_then(|j| j.parse().ok()))
        .collect()
}

/// The kits a later plate line belongs to (§8.3 "Reading a kit"), by index
/// among `kits` (each kit's token and role). mr names a kit by its token, or
/// by "<token> (<role>)" when the token holds two or more roles (mr-codec
/// kits.rs `RoleDecl::label`; S4-9 "Step 6's kit cards"): such a line belongs
/// to that role's kit only.
fn owners(line: &str, kits: &[(&str, &str)]) -> Vec<usize> {
    let mk1 = line.starts_with("kit mk1 plate for seat ");
    let listed: Vec<&str> = line
        .strip_suffix(": one plate each)")
        .and_then(|l| l.rsplit_once("(kits "))
        .map_or_else(Vec::new, |(_, ts)| ts.split(", ").collect());
    (0..kits.len())
        .filter(|&k| {
            let (token, role) = kits[k];
            [token.to_owned(), format!("{token} ({role})")]
                .iter()
                .any(|n| {
                    if mk1 {
                        line.ends_with(&format!("(kit {n})")) || listed.contains(&n.as_str())
                    } else {
                        line.starts_with(&format!("kit {n}, "))
                            || line.starts_with(&format!("kit {n}: "))
                    }
                })
        })
        .collect()
}

/// mr's extra-plate lines (S6-E11): the label, the place, the check and the engrave command.
fn extra_line(line: &str) -> bool {
    line.starts_with("extra plate")
        || line.starts_with("extra mk1 plate for seat ")
        || line.starts_with("for seed ")
}

/// mr's `<k> kit mk1 plates + <e> extra plates` line: `<e>`.
fn extra_plates(line: &str) -> Option<u64> {
    let (left, right) = line.split_once(" + ")?;
    let (k, kits) = left.split_once(' ')?;
    k.parse::<u64>().ok()?;
    if kits != "kit mk1 plate" && kits != "kit mk1 plates" {
        return None;
    }
    let (e, extra) = right.split_once(' ')?;
    (extra == "extra plate" || extra == "extra plates").then_some(())?;
    e.parse().ok()
}

/// "<n> plates", or "1 plate".
fn plates(n: usize) -> String {
    if n == 1 {
        refugium_words::create::W_1_PLATE.to_owned()
    } else {
        format!("{n} plates")
    }
}

/// "<word> <items>" or "<word>s <items>" by how many items, joined by ", ".
fn kind_part(one: &str, many: &str, items: &[String]) -> Option<String> {
    match items.len() {
        0 => None,
        1 => Some(format!("{one} {}", items[0])),
        _ => Some(format!("{many} {}", items.join(", "))),
    }
}

/// Read mr's plate lines (§8.3 "Reading a kit"): one card per kit, in mr's
/// order, each holding its lines and the later lines that belong to it; a
/// kit that does not read so is a plain "Kit" card; the lines that belong
/// to no kit; and the total, when every kit reads so and mr's total line is
/// there.
pub fn read(plate_lines: &[String], ctx: &KitContext) -> Kits {
    read_with(plate_lines, ctx, false)
}

/// Build my own (S6-6, S6-E11): [`read`], with mr's extra-plate lines (the
/// ones no kit owns by §8.3 "Reading a kit") given to the `(creator)` kit, in
/// mr's order, in place of `other_lines`.
pub fn read_owning_extras(plate_lines: &[String], ctx: &KitContext) -> Kits {
    read_with(plate_lines, ctx, true)
}

fn read_with(plate_lines: &[String], ctx: &KitContext, extras_to_creator: bool) -> Kits {
    // The kits' own lines.
    let mut blocks: Vec<(String, String, Vec<String>)> = Vec::new();
    let mut rest: Vec<&String> = Vec::new();
    let mut i = 0;
    while i < plate_lines.len() {
        if let Some((token, role)) = header(&plate_lines[i]) {
            let mut lines = vec![plate_lines[i].clone()];
            i += 1;
            while i < plate_lines.len() && plate_lines[i].starts_with("  ") {
                lines.push(plate_lines[i].clone());
                i += 1;
            }
            blocks.push((token.to_owned(), role.to_owned(), lines));
        } else {
            rest.push(&plate_lines[i]);
            i += 1;
        }
    }
    let kits: Vec<(&str, &str)> = blocks
        .iter()
        .map(|(t, r, _)| (t.as_str(), r.as_str()))
        .collect();
    let mut later: Vec<Vec<String>> = vec![Vec::new(); blocks.len()];
    let mut other_lines = Vec::new();
    let creator = kits.iter().position(|(_, r)| *r == "creator");
    for line in rest {
        let own = owners(line, &kits);
        if own.is_empty() {
            match creator.filter(|_| extras_to_creator && extra_line(line)) {
                Some(c) => later[c].push(line.clone()),
                None => other_lines.push(line.clone()),
            }
        }
        for k in own {
            later[k].push(line.clone());
        }
    }
    let title_of = |token: &str| {
        ctx.titles
            .iter()
            .find(|(t, _)| t == token)
            .map(|(_, title)| title.clone())
    };
    // How many kit headers name each token (S6-3): a person with two or more
    // kits has the role word in each title.
    let count_of = |token: &str| blocks.iter().filter(|(t, _, _)| t == token).count();
    let items: Vec<(String, String, Vec<String>, Vec<String>)> = blocks
        .iter()
        .zip(later)
        .map(|((token, role, lines), later)| {
            let mut notes = lines.clone();
            notes.extend(later);
            (token.clone(), role.clone(), lines.clone(), notes)
        })
        .collect();
    let build = |readers: Option<&[String]>| -> Vec<KitCard> {
        items
            .iter()
            .map(|(token, role, lines, notes)| {
                let env = Env {
                    ctx,
                    title_of: &title_of,
                    count_of: &count_of,
                    helper_reads: readers,
                };
                card(token, role, lines, notes.clone(), &env)
            })
            .collect()
    };
    // Pass 1: which `(helper)` kits read. Pass 2 (S6-10 E10): a kit whose
    // `card: none` executor token has no reading `(helper)` kit is plain too.
    let first = build(None);
    let readers: Vec<String> = first
        .iter()
        .zip(&items)
        .filter(|(c, (_, role, _, _))| role == "helper" && !c.plain)
        .map(|(c, _)| c.token.clone())
        .collect();
    let cards = build(Some(&readers));
    let total = if cards.iter().any(|c| c.plain) {
        None
    } else {
        plate_lines.iter().find_map(|l| extra_plates(l)).map(|e| {
            let n: u64 = cards.iter().map(|c| c.tiles.len() as u64).sum();
            fill(PLATES_TO_ENGRAVE, &[("<total>", &(n + e).to_string())])
        })
    };
    Kits {
        total,
        cards,
        other_lines,
    }
}

/// What `card` reads a kit with besides its own lines.
struct Env<'a> {
    ctx: &'a KitContext,
    title_of: &'a dyn Fn(&str) -> Option<String>,
    /// How many kit headers name a token.
    count_of: &'a dyn Fn(&str) -> usize,
    /// The tokens whose `(helper)` kit reads; `None` on the first pass.
    helper_reads: Option<&'a [String]>,
}

impl KitCard {
    /// The title the exported public kit file carries: the kit's role token in place of
    /// the holder's name (STOP-5 (a), Q1 ruling 2026-12-05); a plain card keeps "Kit".
    pub fn file_title(&self) -> String {
        if self.plain {
            self.title.clone()
        } else if self.multi {
            fill(
                KIT_TITLE_WITH_ROLE,
                &[
                    ("<row title>", &self.token),
                    ("<role>", role_label(&self.role)),
                ],
            )
        } else {
            fill(KIT_TITLE, &[("<row title>", &self.token)])
        }
    }
}

/// One kit's card, or its plain "Kit" card when it does not read so.
fn card(token: &str, role: &str, lines: &[String], notes: Vec<String>, env: &Env) -> KitCard {
    let (ctx, title_of) = (env.ctx, env.title_of);
    let multi = (env.count_of)(token) > 1;
    let plain = || KitCard {
        token: token.to_owned(),
        title: KIT_PLAIN_TITLE.to_owned(),
        notes: notes.clone(),
        plain: true,
        role: role.to_owned(),
        multi,
        ..KitCard::default()
    };
    let (Some(row), Some(seeds), Some(keys)) = (title_of(token), ms1(lines), mk1(lines)) else {
        return plain();
    };
    let key_names: Option<Vec<String>> = keys
        .iter()
        .map(|j| ctx.seat_names.get(*j).cloned())
        .collect();
    let Some(key_names) = key_names else {
        return plain();
    };
    let sealed = lines
        .iter()
        .any(|l| l.starts_with("  sealed in a tamper-evident bag: "));
    let executor = lines.iter().find_map(|l| {
        l.strip_prefix("  card: none (the card and the mk1 plates are with executor ")
            .and_then(|t| t.strip_suffix(')'))
    });
    let no_card_line = match executor {
        Some(t) => match title_of(t) {
            Some(title) => {
                if env.helper_reads.is_some_and(|r| !r.iter().any(|x| x == t)) {
                    return plain();
                }
                let text = if (env.count_of)(t) > 1 {
                    NO_CARD_LINE_EXECUTOR_KIT
                } else {
                    NO_CARD_LINE
                };
                Some(fill(text, &[("<the Executor row's title>", &title)]))
            }
            None => return plain(),
        },
        None => None,
    };
    let mut tiles = Vec::new();
    if executor.is_none() {
        tiles.push(Tile {
            kind: TileKind::Card,
            mark: CARD_MARK.to_owned(),
        });
    }
    tiles.extend(seeds.iter().map(|l| Tile {
        kind: TileKind::Seed,
        mark: l.clone(),
    }));
    tiles.extend(keys.iter().map(|j| {
        Tile {
            kind: TileKind::Key,
            mark: ctx
                .seat_letters
                .get(*j)
                .copied()
                .flatten()
                .map(String::from)
                .unwrap_or_default(),
        }
    }));
    let n = tiles.len();
    let mut parts = Vec::new();
    if executor.is_none() {
        parts.push(refugium_words::create::THE_REFUGIUM_PLATE.to_owned());
    }
    parts.extend(kind_part("seed plate", "seed plates", &seeds));
    parts.extend(kind_part("key plate for", "key plates for", &key_names));
    let count_line = format!("{}: {}", plates(n), parts.join("; "));
    let role_line = fill(
        KIT_ROLE_LINE,
        &[("<role>", role_label(role)), ("<token>", token)],
    );
    let mut spoken = vec![role_line.clone()];
    if sealed {
        spoken.push(SEALED_TAG.to_owned());
    }
    spoken.extend(no_card_line.clone());
    spoken.push(count_line.clone());
    KitCard {
        token: token.to_owned(),
        title: if multi {
            fill(
                KIT_TITLE_WITH_ROLE,
                &[("<row title>", &row), ("<role>", role_label(role))],
            )
        } else {
            fill(KIT_TITLE, &[("<row title>", &row)])
        },
        plates: plates(n),
        role_line,
        tiles,
        sealed,
        no_card_line,
        count_line,
        notes,
        plain: false,
        role: role.to_owned(),
        multi,
        emergency_line: None,
        spoken: spoken.join("\n"),
        key_seats: keys,
    }
}
