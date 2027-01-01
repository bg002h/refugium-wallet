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
/// In place of [Pack it] when KP-62a has no owner to name.
pub const KP_57_NO_OWNER: &str = "This kit cannot be packed: the words on its bag name the \
                                  owner, and nobody on this page is the owner.";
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
/// KP-60 when another seed of the Refugium has the same title (PROPOSED wording, with KP_60C).
pub const KP_60B: &str = "Look in your backup box. More than one seed has the title SEED <L>, so compare the words. Is a plate with the same words as the plate you just read still there too? [Yes, two plates exist] [No, this is the only one]";
/// KP-60B at the next seed of the same person with that title.
pub const KP_60C: &str = "Take the next SEED <L> plate of <name>, one whose words you have not looked for yet, and look in your backup box. Is a plate with the same words as that plate still there too? [Yes, two plates exist] [No, this is the only one]";
/// KP-60 for the only seed of a title whose own plate was typed in the kit sitting, beside one
/// whose root plate was. The record knows only what was typed: a seed with a plate of its own
/// can grow from a root too, and nothing on a plate says so.
pub const KP_60D: &str = "Take <name>'s plate of <seed>: the one for which you typed a SEED <L> plate in the kit sitting, not a root plate. A SEED <L> plate for which you typed a root plate does not count here. If you cannot tell which plate that is, choose No. Look in your backup box. Is a plate with the same words as the plate you took still there too? [Yes, two plates exist] [No, or not sure]";
/// KP_60D where the own plates of several seeds of the title were typed.
pub const KP_60E: &str = "Take a SEED <L> plate of <name> for which you typed a SEED <L> plate in the kit sitting, not a root plate, one whose words you have not looked for yet. A SEED <L> plate for which you typed a root plate does not count here. If you cannot tell which plates those are, choose No. Look in your backup box. Is a plate with the same words as the plate you took still there too? [Yes, two plates exist] [No, or not sure]";
/// KP-60 for a seed that grows from a root plate.
pub const KP_60A: &str = "SEED <L> grows from a root plate and may have no plate of its own in your box. Is that root plate still in your backup box? [Yes, it is there] [No]";
/// KP_60A where several seeds of the title grow from a root: nothing says which is which.
pub const KP_60F: &str = "In the kit sittings of <name> you typed a root plate for more than one SEED <L>, and each may have no plate of its own in your box. Choose one of those whose root plate you have not looked for yet. Is that root plate still in your backup box? [Yes, it is there] [No]";
/// The holder's own plate is not in the box.
pub const KP_61: &str = "Put it back in your backup box. <name>'s kit needs a second plate.";
/// KP-61 for a kit of several seeds; `<seeds>` as `SEED F and SEED G`.
pub const KP_61_SEVERAL: &str =
    "Put them back in your backup box. <name>'s kit needs a second plate of <seeds>.";
/// In `<seeds>`, where the answers do not say which plates of a title lack.
pub const KP_61_OF: &str = "<k> of the SEED <L> plates";
/// KP_61_OF for root-grown seeds beside seeds with plates of their own.
pub const KP_61_OF_ROOTED: &str = "<k> of the SEED <L> plates for which you typed a root plate";
/// KP_61_OF for the others.
pub const KP_61_OF_OWN: &str = "<k> of the SEED <L> plates for which you typed no root plate";
/// Added to KP_61_SEVERAL after a KP_61_OF.
pub const KP_61_COMPARE: &str = " Compare the words to find which your box has none for.";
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

// When something goes wrong (spec 10).
/// "This kit is gone".
pub const KP_70: &str = "What happened to <name>'s kit? [It was lost or stolen, or I am not sure] [It was destroyed, and I am sure]";
/// Destroyed.
pub const KP_71: &str = "Then make the same kit again. The cards and the page can be made here; the seed plate comes from your box.";
/// Lost.
pub const KP_72: &str = "Someone may have <name>'s seed.";
/// Destroyed, and every seed was only with the person.
pub const KP_73: &str = "You have no plate of SEED <L>, so this kit cannot be made again. If <name>'s signing device still works, move the coins now to new wallets.";
/// A new kit after `lost`, or for a seed that may be copied.
pub const KP_74: &str = "A new kit for these wallets would hold a seed that someone else may have. Make new wallets first.";
/// Always last under the danger lines.
pub const KP_75: &str = "After the move, old kits can still open the old wallets. Keep plate 1 secret. If a new wallet uses the same seed, that plate still holds it. New kits are needed for: <names of every person but the owner>. Do not stop until they have them. [Make new wallets] [The coins are in new wallets]";
/// A seed that may be copied.
pub const KP_76: &str = "Someone may have copied this seed.";
/// The broken seal.
pub const KP_76A: &str =
    "Did <name> open it, and is <name> sure that nobody else had plate 1? [Yes] [No, or not sure]";
/// KP_76A for a person with several seeds.
pub const KP_76A_SEVERAL: &str = "Did <name> open it, and is <name> sure that nobody else had any of <name>'s seed plates? [Yes] [No, or not sure]";
/// KP-76a answered yes.
pub const KP_76B: &str = "Then nothing is lost: <name> has only seen the wallets and balances. Take the kit back, check it and put it in a new bag.";
/// Somebody else got the kit.
pub const KP_77: &str = "Get it back today. They may have copied the seed. With <name>'s seed, <other> can: <CV lines for both people's seats together, Now first>. Make new wallets without <name>'s seed and move the coins, even if you get the kit back.";
/// A danger line: now.
pub const KP_80: &str =
    "**Act today.** It can spend everything in <w>, alone, now. Move the coins at once.";
/// A danger line: after a waiting time.
pub const KP_81: &str = "**Act today.** It can spend, alone, any money that has rested in <w> for <W> blocks (<d1> to <d2> days). At risk now: <amount>. Open <w> and choose Refresh the wait. Then make new wallets without this seed and move the coins.";
/// A danger line: from a block or a date.
pub const KP_82: &str = "It cannot spend from <w> alone before block <H>, expected between <month year> and <month year>. Make new wallets without this seed and move the coins well before then.";
/// KP-82 with no node, after its months are left out.
pub const KP_82_NO_NODE: &str =
    "No synced node is available, so this program cannot see whether that block has come.";
/// A danger line: nothing alone.
pub const KP_84: &str = "It cannot spend alone. With <k> more of <names> it can spend from <w>. Make new wallets without this seed and move the coins.";
/// KP-81's amount with no node.
pub const KP_81_NO_NODE: &str =
    "not known, because no synced node is available. Treat it as everything in <w>.";
/// KP-81's amount for a waiting time counted in days.
pub const KP_81_DAYS: &str = "not known. Treat it as everything in <w>.";
/// KP-81's added sentence when a coin is not yet old enough.
pub const KP_81_MORE: &str = "More becomes at risk as it rests longer.";
/// The coins are in new wallets: the question.
pub const KP_85: &str = "Is every wallet of this Refugium empty, and is every payment out of them confirmed? Coins sent to an old address later can still be spent by old kits. Keep the old card. [Yes] [No]";
/// KP-85 answered yes, on a synced node that does not show this Refugium's coins.
pub const KP_85_NOT_SEEN: &str = "This program cannot see the coins of this Refugium on this node yet, so nothing was saved. Go to the dashboard: it says what to do. When it shows the amounts, press The coins are in new wallets again.";
/// KP-85 answered yes while a payment out of these wallets has 0 confirmations.
pub const KP_85_UNCONFIRMED: &str = "A payment out of these wallets is not confirmed yet, so nothing was saved. If it stays unconfirmed, check its status in the sending wallet before taking further action. When it is confirmed, press The coins are in new wallets again.";
/// KP-85 answered yes while the node set up in the program does not answer.
pub const KP_85_NO_ANSWER: &str = "The node this program is set up with has not answered, so nothing was saved. Start it, press Connect on the Node screen, then press The coins are in new wallets again. If that node is gone for good: on the Node screen, type another file into Cookie file, then press Forget under each file in the list.";
/// Coins are still seen.
pub const KP_86: &str = "<w> still holds <amount>. Move it first.";
/// Core counts newly mined coins, which no list of coins holds.
pub const KP_86_MINED: &str =
    "Bitcoin Core also counts <amount> in newly mined coins that cannot be spent yet.";
/// A wallet for which it cannot be worked out what the seed can do.
pub const DANGER_UNKNOWN: &str = "**Act today.** This program cannot tell what the seed can do in <w>. Treat it as able to spend everything there now, and move the coins.";
/// Other people's seeds are counted too.
pub const KP_87: &str =
    "The seeds of <names> may be in wrong hands too. The lines below count all of them together.";
/// On a given or packed row after the coins moved.
pub const KP_83: &str = "<name> holds an old kit. It can still open the old wallets. Keep plate 1 secret. If a new wallet uses the same seed, that plate still holds it. Make the new kit on the new Refugium's Kits page.";

// Words of refugium-view `kits/gone.rs` (Studio P0, B-18).
pub fn or_whichever_comes_first(p1: impl std::fmt::Display) -> String {
    format!(" or {}, whichever comes first", p1)
}
pub fn or_whichever_comes_first_2(p1: impl std::fmt::Display) -> String {
    format!(", or {}, whichever comes first", p1)
}
pub fn act_today(line: impl std::fmt::Display) -> String {
    format!("**Act today.** {line}")
}

/// T-LW-61.
pub const LW_61: &str = "Nobody, you included, can move this money before {when}. Make new wallets without this seed now, so that the money can go there as soon as somebody can sign.";

/// T-LW-62.
pub const LW_62: &str = " Nobody, you included, can move the money in <w> before {when}.";

/// T-LW-63.
pub const LW_63: &str = "Make new wallets without this seed now. Then open <w> with a node connected: it says whether the coins can be moved yet. Move them as soon as they can.";

/// T-LW-65.
pub const LW_65: &str = " Only those whose way to spend is open now can sign. Open <w> with a node connected: its list says when each way opens. The \"Spend from\" lines on each person's page in Kits say whose way it is. Use the signing devices of those people.";

/// From `kits/gone/locked.rs`.
pub const MAKE_WALLETS_VERB: &str = "Make";

/// From `kits/gone/locked.rs`.
pub const NO_ONE_CAN_MOVE_THIS_MONEY: &str = "Nobody, you included, can ever move this money.";

/// From `kits/gone/locked.rs`.
pub const OPEN_AND_REFRESH_BEFORE_MAKING: &str = "Open <w> and choose Refresh the wait. Then make";
