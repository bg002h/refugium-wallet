//! What the key plates say of the wallet that all the keys make together: each
//! plate names wallets, or none. mr's verdict ([`mr_codec::ties`]), taken from
//! the plates as they were read. A key record names nothing and is no plate: its
//! key counts, but a plate made from it says nothing of the wallet.

use std::collections::{BTreeMap, BTreeSet};

use miniscript::bitcoin::bip32::Xpub;
use mr_codec::api::{self, Network, PlateUse};
use mr_codec::app::ties::{Given, Held, held, judged};
use mr_codec::app::{common, keys};
use mr_codec::card::Card;
use mr_codec::plates::{KeyInput, SeatVerb, parse_record};
use mr_codec::seating::{SeatingCard, SeatingInputs, seat};
use mr_codec::ties::{CardTies, Said};

/// The verdict on the key plates of a Restore.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum PlateTies {
    /// Nothing to say: a plate names each wallet the keys make, or no plate was
    /// given, or the keys do not seat (mr's own refusal says why).
    #[default]
    Nothing,
    /// The plates name no wallet.
    NoWallet,
    /// A wallet that the plates name was not compared: mr's note on it.
    NotCompared(String),
    /// This card is an addendum and the plates were made for its parent card: mr
    /// asks for that card, and the plates are not called another wallet's.
    ParentWanted,
    /// The keys make a wallet that no plate names, though one names another.
    Wrong,
}

/// The verdict, and beside it the plates that name only other wallets although a
/// plate names this one: each key may be in both wallets, or be here by mistake.
/// Each plate by its number among the keys given, from 1.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct OfPlates {
    pub(crate) said: PlateTies,
    pub(crate) strays: Vec<usize>,
}

/// The verdict on a Check's keys: `read` as they were given, `made` the same
/// keys, in the same order, as mr's verify gets them. A stray has the number of
/// the first value of `read` that it is in.
pub(super) fn of_check(
    card: &[String],
    read: &[String],
    made: &[String],
    network: Network,
) -> OfPlates {
    let values = read;
    let run = || {
        let card = common::read_card(card, network).ok()?;
        let given = |k: &[String]| keys::read("--keys", k, None, &mut Default::default()).ok();
        let (read, made) = (given(read)?, given(made)?);
        let sc = common::seating_card(&card, network);
        let mut inputs = SeatingInputs::new(SeatVerb::Verify);
        inputs.keys = &made.inputs;
        inputs.bindings = Some(&made.bindings);
        let mut seated = seat(&sc, &inputs).ok()?;
        seated
            .apply_bindings(&sc, &made.bindings, &made.inputs)
            .ok()?;
        let mut of = verdict(
            &card,
            network,
            &held(&sc, &seated.seats).ok()?,
            &read.inputs,
        )?;
        let keys = keys::merged(values);
        for k in &mut of.strays {
            *k = keys.get(*k - 1)?.first;
        }
        Some(of)
    };
    run().unwrap_or_default()
}

/// The verdict on the plates among `keys`, the seats of `card` having the keys
/// `held`; `None` when it cannot be worked out.
pub(super) fn verdict(
    card: &Card,
    network: Network,
    held: &[Held],
    keys: &[KeyInput],
) -> Option<OfPlates> {
    let only = |said| OfPlates {
        said,
        strays: Vec::new(),
    };
    let given = Given {
        keys,
        seeds: None,
        verb: SeatVerb::Verify,
    };
    let Some(judged) = judged(std::slice::from_ref(card), 0, network, held, given).ok()? else {
        return Some(only(PlateTies::Nothing));
    };
    if judged.parent_wanted().is_some() {
        return Some(only(PlateTies::ParentWanted));
    }
    let said = match judged.said() {
        Said::Fine | Said::NotCompared { note: None } => PlateTies::Nothing,
        Said::Untied => PlateTies::NoWallet,
        Said::NotCompared { note: Some(note) } => PlateTies::NotCompared(note),
        Said::Wrong => return Some(only(PlateTies::Wrong)),
    };
    // Which plates those are is mr's own judgement too: `verify` warns of each, and of nothing
    // else in this report, by the plate's number.
    let strays = judged
        .report(SeatVerb::Verify, &|_| true, false, false)
        .warnings
        .iter()
        .map(|w| {
            w.strip_prefix("key plate ")?
                .split(' ')
                .next()?
                .parse()
                .ok()
        })
        .collect::<Option<_>>()?;
    Some(OfPlates { said, strays })
}

/// The seats that some shape of `card` uses.
fn used(card: &Card) -> BTreeSet<u8> {
    (0..card.shape_count())
        .filter_map(|k| card.shape(k).ok())
        .flat_map(|s| s.seats())
        .collect()
}

/// The verdict once every seat that `card` uses has its key in `keys`, by seat;
/// `None` before that.
pub(super) fn once_complete(
    card: &Card,
    network: Network,
    keys: &[Option<Xpub>],
    plates: &[KeyInput],
) -> Option<OfPlates> {
    let held = held_by(card, network, keys)?;
    (held.len() == used(card).len())
        .then(|| verdict(card, network, &held, plates))
        .flatten()
}

/// The keys of `keys`, by seat, at the seats that `card` uses.
fn held_by(card: &Card, network: Network, keys: &[Option<Xpub>]) -> Option<Vec<Held>> {
    let paths = SeatingCard::of(card, network).paths().ok()?;
    let at = |seat: u8| {
        Some(Held {
            seat,
            path: paths.get(usize::from(seat))?.clone(),
            xpub: (*keys.get(usize::from(seat))?)?,
        })
    };
    Some(used(card).into_iter().filter_map(at).collect())
}

/// Why no plates are made again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum NotMade {
    /// The plates read are not of one Refugium; the wallets that the keys make.
    NotOfOne(Vec<[u8; 4]>),
    /// mr does not read the card, or refuses a key.
    Refused,
}

/// The plate of every seat in `records` (each `[fingerprint/path]xpub`) that the card uses,
/// made again for a kit in one call that has all the keys, so that a wallet's plates have one
/// form: each names its wallets, by those keys. Where the plates `read` name no wallet,
/// nothing shows that the keys belong together, and none of the made ones says that they do.
pub(crate) fn made_again(
    card: &[String],
    network: Network,
    records: &BTreeMap<u8, String>,
    read: &[String],
) -> Result<BTreeMap<u8, Vec<String>>, NotMade> {
    let decoded = common::read_card(card, network).map_err(|_| NotMade::Refused)?;
    let mut held: Vec<Option<Xpub>> = decoded.card_seats().xpubs.clone();
    for (seat, record) in records {
        let key = parse_record(1, record).map_err(|_| NotMade::Refused)?;
        *held.get_mut(usize::from(*seat)).ok_or(NotMade::Refused)? = Some(key.xpub);
    }
    let read =
        keys::read("--keys", read, None, &mut Default::default()).map_err(|_| NotMade::Refused)?;
    let said = held_by(&decoded, network, &held)
        .and_then(|h| verdict(&decoded, network, &h, &read.inputs))
        .ok_or(NotMade::Refused)?
        .said;
    let purpose = match said {
        PlateTies::Wrong | PlateTies::ParentWanted => {
            let own =
                CardTies::of_card_with(&decoded, &|i| held.get(usize::from(i)).copied().flatten())
                    .map_err(|_| NotMade::Refused)?;
            return Err(NotMade::NotOfOne(
                own.shapes.iter().filter_map(|s| s.tie.known()).collect(),
            ));
        }
        PlateTies::NoWallet | PlateTies::NotCompared(_) => PlateUse::Read,
        PlateTies::Nothing => PlateUse::Cut,
    };
    let used = used(&decoded);
    let bound = records
        .iter()
        .filter(|(i, _)| used.contains(i))
        .map(|(i, r)| format!("@{i}={r}"))
        .collect();
    api::record_plates(card.to_vec(), bound, network, purpose)
        .map_err(|_| NotMade::Refused)?
        .iter()
        .map(|plate| {
            let (seat, strings) = plate.strip_prefix('@')?.split_once('=')?;
            let strings = strings.split_whitespace().map(str::to_owned).collect();
            Some((seat.parse().ok()?, strings))
        })
        .collect::<Option<_>>()
        .ok_or(NotMade::Refused)
}

/// The plate of the key `record` that names `ties`.
pub(crate) fn plate_of(record: &str, ties: &[[u8; 4]]) -> Option<Vec<String>> {
    let key = parse_record(1, record).ok()?;
    let fp = key.fingerprint.filter(|f| f.to_bytes() != [0; 4]);
    mk_codec::encode(&mk_codec::KeyCard::new(
        ties.to_vec(),
        fp,
        key.path,
        key.xpub,
    ))
    .ok()
}

/// An mk1 plate's key as `[fingerprint/path]xpub`, and the wallets that the plate names.
pub(crate) fn record_of(strings: &[String]) -> Option<(String, Vec<[u8; 4]>)> {
    let parts: Vec<&str> = strings.iter().map(String::as_str).collect();
    let key = mk_codec::decode(&parts).ok()?;
    let fp = key.origin_fingerprint.unwrap_or_default();
    let path = key.origin_path.to_string();
    let origin = if path.is_empty() {
        fp.to_string()
    } else {
        format!("{fp}/{path}")
    };
    Some((format!("[{origin}]{}", key.xpub), key.wallet_ties))
}
