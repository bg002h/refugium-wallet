//! The words of the Kits page after a kit is ready: pack, give and the yearly look (spec 9).

/// Pack: one line for each thing missing; here a seed plate.
pub const KP_57: &str =
    "Plate <k> has not been checked. Everything in a kit must be right before you close it.";
/// KP-57 for a card.
pub const KP_57_CARD: &str =
    "Card <k> has not been checked. Everything in a kit must be right before you close it.";
/// KP-57 for the page.
pub const KP_57_PAGE: &str = "<name>'s page must be made before you pack.";
/// KP-57 for the passphrase.
pub const KP_57_PASSPHRASE: &str = "You have not said yet how <name> will get the passphrase.";
/// Pack or give: the person's record changed while the questions were open.
pub const KIT_CHANGED: &str = "This kit has changed since you started. Start again.";
/// KP-59 when the typed title is another seed of the same person.
pub const KP_59_OTHER: &str =
    "That is <name>'s plate of SEED <L2>. The plate of SEED <L> is needed now.";
/// KP_59_OTHER for a person with two seeds of one letter.
pub const KP_59_OTHER_LETTERS: &str =
    "SEED <L2> is the title of another plate of <name>. The plate of SEED <L> is needed now.";
/// Pack: the second seed plate, by its title.
pub const KP_58: &str = "Now fetch <name>'s second seed plate. Leave it put away until this moment. Read its title from the steel and type it. If you cannot find it, choose the button. [I cannot find it]";
/// KP-58 for a paper copy.
pub const KP_58_PAPER: &str = "Now fetch <name>'s second seed plate. Leave it put away until this moment. Read its title from the paper and type it. If you cannot find it, choose the button. [I cannot find it]";
/// Pack: another seed has the same title.
pub const KP_58A: &str = "<other>'s seed plate has the same title. Did this one come out of the envelope marked <NAME>, SECRET? [Yes] [No, or not sure]";
/// KP-58a answered no.
pub const KP_58B: &str = "Do not pack it. On the offline computer run the kit sitting for <name> again, choose have, and type this plate as the second copy.";
/// Pack: a wrong title.
pub const KP_59: &str = "That is not <name>'s seed plate. It should say SEED <L>: DEVICE.";
/// Pack: one person with two seeds of one letter, at the second of them.
pub const KP_58C: &str = "<name> has two different seeds with the title SEED <L>. Are both plates in front of you, and are their words different? [Yes] [No, or not sure]";
/// Pack: the holder's own plate.
pub const KP_60: &str = "Look in your backup box. Is a SEED <L> plate still there too? [Yes, two plates exist] [No, this is the only one]";
/// KP-60 for a seed that grows from a root plate.
pub const KP_60A: &str = "SEED <L> grows from a root plate and may have no plate of its own in your box. Is that root plate still in your backup box? [Yes, it is there] [No]";
/// The holder's own plate is not in the box.
pub const KP_61: &str = "Put it back in your backup box. <name>'s kit needs a second plate.";
/// KP-61 for a kit of several seeds; `<seeds>` as `SEED F and SEED G`.
pub const KP_61_SEVERAL: &str =
    "Put them back in your backup box. <name>'s kit needs a second plate of <seeds>.";
/// A co-signer's pouch.
pub const KP_62: &str = "Put the plates, the cards and the page in a pouch. Outside, write only <NAME>. Pack one kit, close it, then start the next.";
/// KP-62 for a co-signer's page with a date block or a rest block.
pub const KP_62_STICK: &str = "Put the plates, the cards, the page and a USB stick that holds a copy of Refugium Wallet in a pouch. Outside, write only <NAME>. Pack one kit, close it, then start the next.";
/// The sentence KP-62 takes for the holder's own spare set.
pub const KP_62_OWN: &str = "Keep it in another place than your box.";
/// An heir's sealed bag.
pub const KP_62A: &str = "Put every plate, every card and the page in one sealed bag, with a USB stick that holds a copy of Refugium Wallet. Outside, write only: <NAME>. Kit of <day>. Sealed by <owner>. If you find it open, tell <owner>. Type the number printed on the bag, or none:";
/// A co-signer's seed with a passphrase.
pub const KP_62B: &str = "Put the seed plate in its own envelope and keep it apart from the cards and the page: somebody who has both can try out passphrases.";
/// An heir's bag sealed under the old rule.
pub const KP_62C: &str = "Do not open the bag. Put the second seed plate, the page and a USB stick that holds a copy of Refugium Wallet in one envelope marked <NAME>, SECRET, and keep it with the bag. Type the number printed on the bag, or none:";
/// The row of an old bag's cards.
pub const OLD_BAG_CARDS: &str = "cards: sealed in the first sitting, not looked at since";
/// The plate the holder keeps.
pub const KP_63: &str = "Tell <name> that you keep a plate of SEED <L> too. It is not on the page, so that a thief does not learn it.";
/// Give a pouch.
pub const KP_64: &str = "Give it to <name> in person. Before <name> leaves, let <name> open it and read you the title of plate <n>. Type it:";
/// Asked after a right title that another person's plate shares.
pub const KP_64A: &str = "<other>'s seed plate has the same title. Let <name> read you whose kit the first line of the page names. Type that name:";
/// Give a bag.
pub const KP_65: &str = "Read the name and the bag number back to each other. Do not open it. Type the bag number <name> reads to you:";
/// Give a bag without a number.
pub const KP_65A: &str =
    "Read the name on the bag back to each other. Do not open it. Type the name:";
/// Unpack a bag.
pub const KP_66: &str =
    "The seal must be broken for this. The kit then needs a new bag. [Unpack] [Cancel]";
/// The box's page: asked once per seed.
pub const KP_90: &str = "Is SEED <L> (<name>), or the root plate it grows from, in this box? [Its own plate] [Its root plate] [No]";
/// The box's page: asked after each No.
pub const KP_90A: &str = "Is the card with <name>'s key in this box? [Yes] [No]";
/// A given kit.
pub const KP_67: &str = "<name> holds this kit since <day>.";
/// Give: a wrong word.
pub const KP_68: &str =
    "That is not what is on this kit. Is this the right bag? Do not give it yet.";
/// The yearly look.
pub const KP_69: &str = "Look at <name>'s seal. [It is closed] [It is open or gone]";
/// KP-69 for a kit that only counts as given: it has no seal.
pub const KP_69A: &str = "Does <name> still have the kit? [Yes, it is there] [No, it is gone]";
/// KP-69's sentence for a waiting time under one day.
pub const KP_69_REST_SHORT: &str = "<name> can spend from <w> alone when money has rested there for less than a day. If you do not want that yet, open <w> and choose Refresh the wait before then.";
/// KP-69's sentence for a person who can spend alone after a waiting time.
pub const KP_69_REST: &str = "<name> can spend from <w> alone when money has rested there for <d1> days. If you do not want that yet, open <w> and choose Refresh the wait before then.";
/// KP_69_REST for a waiting time counted in days.
pub const KP_69_REST_DAYS: &str = "<name> can spend from <w> alone when money has rested there for about <D> days. If you do not want that yet, open <w> and choose Refresh the wait before then.";
/// KP-69's sentence for a wallet that no one person can open.
pub const KP_69_MORE: &str = "<w> needs more than one person to sign: ask each of <names of the people in such a path> whether they still can.";
/// KP_69_MORE with one person to ask.
pub const KP_69_MORE_ONE: &str =
    "<w> needs more than one person to sign: ask <name> whether they still can.";
