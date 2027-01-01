//! The pages of a kit (spec 8): the cover lines CV-01 to CV-21, the covers of 8.3 and 8.4, the
//! plate table and the box's own page (8.6). `<...>` are places the builder fills.

/// The only locked or open path needs this person alone.
pub const CV_01: &str = "Spend from <w> alone.";
/// CV-02.
pub const CV_02: &str = "Spend from <w> together with <k> of <names>.";
/// CV-02 when k is the whole list.
pub const CV_02_ALL: &str = "Spend from <w> together with <names>.";
/// CV-03, the sets joined.
pub const CV_03: &str = "Spend from <w> together with <sets>.";
/// CV-04 and, with "together with" for "alone", CV-06.
pub const CV_04: &str = "Spend from <w> alone <lock>.";
/// CV-04 to CV-06 once more, for the newest money that can be there, when that waits longer.
pub const NEWER_MONEY: &str = "Newer money: <line>";
/// CV-05 and, with "together with" for "alone", CV-06.
pub const CV_05: &str = "Spend from <w>, alone, <lock>.";
/// What CV-06 puts in place of "alone".
pub const TOGETHER: &str = "together with <names>";
/// CV-07.
pub const CV_07: &str = "You cannot spend alone.";
/// CV-07a.
pub const CV_07A: &str = "Until then you cannot spend that money alone.";
/// CV-08.
pub const CV_08: &str = "<name> can later spend from <w> without you: <lock>.";
/// CV-08 once the block or date has come.
pub const CV_08_NOW: &str = "<name> can now spend from <w> without you.";

/// A block height, with the months.
pub const FROM_BLOCK: &str = "from block <H>, expected between <from> and <to>";
/// A block height without a synced node's months.
pub const FROM_BLOCK_BARE: &str = "from block <H>";
/// A calendar date.
pub const FROM_DATE: &str = "from <date>";
/// A waiting time in blocks, as CV-05 says it; `<wait>` is `mr`'s "<W> blocks (<d1> to <d2> days)".
pub const RESTED_THERE: &str = "money that has rested there for <wait>";
/// The same, as CV-08 says it.
pub const RESTED: &str = "money that has rested for <wait>";
/// A waiting time counted in days.
pub const ABOUT_DAYS: &str = "about <D> days";
/// A waiting time that also has a block.
pub const NOT_BEFORE_BLOCK: &str = ", but not before block <H>, expected between <from> and <to>";
/// The same without the months.
pub const NOT_BEFORE_BLOCK_BARE: &str = ", but not before block <H>";
/// A waiting time that also has a calendar date.
pub const NOT_BEFORE_DATE: &str = ", but not before <date>";

/// The plates a line needs, put before its full stop.
pub const PLATE_OF_LINE: &str = " (plate <n>)";
/// The same for two or more plates.
pub const PLATES_OF_LINE: &str = " (plates <n>)";

/// The first line of a cover.
pub const FIRST_LINE: &str =
    "<NAME>'S KIT. <plates> and <cards>, for the <wallets>. Made by <owner> on <day>.";
/// One seed plate.
pub const ONE_PLATE: &str = "1 seed plate";
/// Several seed plates.
pub const SEED_PLATES: &str = "<n> seed plates";
/// One card.
pub const ONE_CARD: &str = "1 card";
/// Several cards.
pub const CARDS: &str = "<n> cards";
/// One wallet in the first line.
pub const ONE_WALLET: &str = "wallet <w>";
/// Several wallets in the first line.
pub const WALLETS: &str = "wallets <list>";
/// The second line.
pub const ONE_CARD_LINE: &str =
    "This Refugium has one card for all its wallets. Anyone who has this kit can see all of them.";
/// The start of the co-signer's lines.
pub const WHAT_YOU_CAN_DO: &str =
    "WHAT YOU CAN DO. See the money. Get a new receiving address. <lines>";
/// The co-signer's lines of other people.
pub const LATER_OTHERS: &str = "LATER, OTHERS CAN SPEND WITHOUT YOU. <lines>";
/// The same when one of the lines says "now".
pub const NOW_OTHERS: &str = "OTHERS CAN SPEND WITHOUT YOU. <lines>";
/// The heir's lines.
pub const WHEN_YOU_CAN: &str = "WHEN YOU CAN SPEND. <lines>";
/// Said after the heir's date lines.
pub const MOVED_LATER: &str = "<owner> may have moved a date later. Refugium Wallet shows it.";
/// One secret plate.
pub const PLATE_SECRET: &str = "PLATE 1 (SEED <L>) IS YOUR SECRET. Anyone who has it can sign as you. The 12 to 24 words you get from it are the same secret. Never photograph it. Never type it into a phone, a website or a computer that goes online. Refugium Wallet will never ask for it. If a program or website does, it is a fake: stop.";
/// Several secret plates.
pub const PLATES_SECRET: &str = "PLATES <list> ARE YOUR SECRETS. Anyone who has one of them can sign as you. The 12 to 24 words you get from any of them are the same secret as that plate. Never photograph them. Never type them into a phone, a website or a computer that goes online. Refugium Wallet will never ask for them. If a program or website does, it is a fake: stop.";
/// One plate of [`PLATES_SECRET`]'s list.
pub const PLATE_AND_SEED: &str = "<n> (SEED <L>)";
/// CV-10.
pub const CV_10: &str = "Plate <n> is not enough. This seed also needs a passphrase, which is not in this kit. Without it your device shows a wrong, empty wallet.";
/// CV-11.
pub const CV_11: &str = "<owner> arranged to give it to you separately.";
/// The cards.
pub const THE_CARDS: &str = "THE CARDS CANNOT SPEND, BUT THEY SHOW YOUR BALANCES. Keep them as private as a bank statement.";
/// What "plate 1" reads with several.
pub const ANY_PLATE: &str = "any of your seed plates";
/// A copy of the card now accompanies the original executor instructions.
pub const EXECUTOR_CARD: &str =
    "This page includes the card even if the original notes say it is with an executor.";
/// Getting the program and checking it, a paragraph for each step. `<key>` is
/// `refugium_view::kits::RELEASE_KEY`. The page is all the reader has when the web page is a
/// thief's, so every step stands here. What is typed stands in brackets, so that nobody takes a
/// full stop for a part of it.
pub const TO_GET: [&str; 6] = [
    "TO GET REFUGIUM WALLET. Get it only from <address>, under Releases, and ask a second person you trust to check the address. Never take it from a search, an advertisement or a link somebody sends you. Then check it, before you open it. Do that only by the steps A to D on this paper, never by steps on a web page: a thief can change a web page, but not this paper.",
    "A. Save into one empty folder: SHA256SUMS, SHA256SUMS.minisig and the file for your computer. On Windows its name ends in windows-x86_64.zip, on Debian and Ubuntu in linux-x86_64.deb, on another Linux in linux-x86_64.tar.gz.",
    "B. Get the program minisign, never from a search and never from the address above. On Linux: the package minisign of your system. If it has none: from https://jedisct1.github.io/minisign/ the file that ends in linux.tar.gz; copy minisign out of its folder x86_64 into your folder, and in step C type ./minisign in place of minisign. On Windows: from https://jedisct1.github.io/minisign/ the file that ends in win64.zip; copy minisign.exe out of its folder x86_64 into your folder.",
    "C. In a terminal (on Windows: PowerShell), in your folder, type what stands between the brackets, without them, as one line: [minisign -Vm SHA256SUMS -P <key>] On Windows it begins with .\\minisign in place of minisign. Capital and small letters count. It must say: Signature and comment signature verified.",
    "D. In the same way, on Linux: [sha256sum --ignore-missing -c SHA256SUMS] It must say OK after the name of your file. On Windows: [Get-FileHash .\\* | Format-List] and then [type SHA256SUMS] The long number above the name of your file must be the one beside its name in the list; here capital letters do not matter.",
    "If anything is different, type it once more. If it stays different, if you cannot do this or if that address is gone, do not open the file: use the copy on the USB stick, if one came with this page. How to start it is in README.txt inside the .zip and the .tar.gz. The .deb is installed with [sudo apt install ./NAME], with the whole name of the file for NAME; then it is in the menu of programs.",
];
/// What the reader types off [`TO_GET`], besides our own address and the key. None of it is broken
/// across two lines of the paper.
pub const TO_GET_TYPED: [&str; 6] = [
    "https://jedisct1.github.io/minisign/",
    "[minisign -Vm SHA256SUMS -P",
    "[sha256sum --ignore-missing -c SHA256SUMS]",
    "[Get-FileHash .\\* | Format-List]",
    "[type SHA256SUMS]",
    "[sudo apt install ./NAME]",
];
/// Looking before a release key is available.
pub const TO_LOOK: &str = "TO LOOK. You need an unpruned Bitcoin Core node. Get Refugium Wallet only from <address>, and ask a second person you trust to check the address. Never take it from a search, an advertisement or a link somebody sends you. Install it, choose \"<open>\", and scan the squares on this page. You do not need <plate>. It asks for a wallet birth code: this page has none, go on without it.";
/// Looking with the instructions above.
pub const TO_LOOK_CHECKED: &str = "TO LOOK. You need an unpruned Bitcoin Core node. Get and check Refugium Wallet as above, choose \"<open>\", and scan the squares on this page. You do not need <plate>. It asks for a wallet birth code: this page has none, go on without it.";
/// Step two of the date and rest instructions follows the same choice as TO LOOK.
pub const GET: &str = "Get Refugium Wallet as TO LOOK says above. If that address is gone, use the copy on the USB stick that came with this page.";
/// Step two when a key is printed.
pub const GET_CHECKED: &str =
    "Get and check Refugium Wallet as this page says under TO GET REFUGIUM WALLET.";
/// The first sentence of TO SPEND with one seed.
pub const PUT_SEED: &str = "Put plate 1's seed into a signing device.";
/// The first sentence of TO SPEND with several.
pub const PUT_SEEDS: &str = "Put the seeds into signing devices: <needs>.";
/// One wallet's plate.
pub const NEEDS: &str = "<w> needs plate <n>";
/// One wallet whose line needs more than one plate.
pub const NEEDS_BOTH: &str = "<w> needs plates <n>";
/// A path with more signing sets than can be listed.
pub const ENOUGH_OF: &str = "enough of";
/// Added when the lines differ.
pub const AS_ITS_LINES_SAY: &str = ", as its lines say";
/// The rest of TO SPEND.
pub const TO_SPEND: &str = "TO SPEND. Use a new or empty device, and no other unless its own seed is backed up: the seed you load replaces the one the device holds. <first> If it can scan a seed code, scan the square code on the plate. If not, it needs words: follow \"to put a seed on a signer\" in the notes behind this page. Never type the ms1 line into the device. If you wrote words from a plate on paper, burn that paper when the device has them.";
/// The rest of TO SPEND on a page without notes (CV-20).
pub const TO_SPEND_BARE: &str = "TO SPEND. Use a new or empty device, and no other unless its own seed is backed up: the seed you load replaces the one the device holds. <first> If it can scan a seed code, scan the square code on the plate. If not, it needs words. Get them with the program ms on a computer that never goes online: type ms decode - and press Enter, type the ms1 line of the plate, press Enter, then press Ctrl and D. Type the words it shows into the device. Never type the ms1 line into the device. If you wrote words from a plate on paper, burn that paper when the device has them.";
/// Losing the page.
pub const IF_YOU_LOSE: &str = "IF YOU LOSE THIS PAGE. You can still look and spend, but you need your signing device first: it gives your own public key.";
/// A lost plate.
pub const PLATE_LOST: &str = "IF A PLATE IS LOST OR STOLEN. Tell <owner> today.";
/// Added when another co-signer is there.
pub const IF_DIED_TELL: &str = " If <owner> has died, tell <names>.";
/// The last line, no plate brought, one seed.
pub const ASK_ONE: &str = "Ask <owner> before you treat plate 1 as the only plate.";
/// The last line, no plate brought, several seeds of the kit.
pub const ASK_MANY: &str =
    "Ask <owner> before you treat plates <list> as the only plates of their seeds.";
/// The one seed was brought.
pub const ONLY_PLATE: &str = "This is the only plate <owner> knows of. <owner> cannot replace it.";
/// Every plate was brought.
pub const ALL_BROUGHT: &str = "Plates <list> are the only plates of their seeds that <owner> knows of. <owner> cannot replace them.";
/// One plate of several was brought.
pub const ONE_BROUGHT: &str =
    "Plate <n> is the only plate of its seed that <owner> knows of. <owner> cannot replace it.";
/// An heir before the date.
pub const BEFORE_THEN: &str = "BEFORE THEN you can see the money, but your kit cannot move it. If you opened this bag early, the money has not moved. Hide <plate> <where>, and ask <owner> for a new bag.";
/// The same for money that must rest.
pub const BEFORE_THAT: &str = "BEFORE THAT you can see the money, but your kit cannot move it. If you opened this bag early, the money has not moved. Hide <plate> <where>, and ask <owner> for a new bag.";
/// [`BEFORE_THEN`]'s plate with several.
pub const ALL_PLATES: &str = "all your seed plates";
/// Where one plate is hidden.
pub const WHERE_IT: &str = "where only you can reach it";
/// Where several are hidden.
pub const WHERE_THEM: &str = "where only you can reach them";
/// The owner has died.
pub const DIED: &str = "IF <OWNER> HAS DIED, KEEP EVERY STEEL PLATE AND EVERY PAPER YOU FIND AMONG <OWNER>'S THINGS. THROW NOTHING AWAY.";
/// Who can still use a wallet.
pub const STILL_USE: &str = "<names> can still use <w>.";
/// After [`STILL_USE`].
pub const TALK_TO_THEM: &str = "Talk to them.";
/// The co-signer who is also an heir.
pub const TALK_TO: &str = "Talk to <names>.";
/// No stranger.
pub const NO_STRANGER: &str = "<warning> Never give, send, photograph or read out <plate> to anybody. The same holds for <whose> words. Whoever asks for them, by phone, by letter or at your door, is a thief, even one who says the bank, the police, a court or the makers of this program sent them. Only <owner>, in person, may ever need you to bring <plate>.";
/// Before the money moves.
pub const BEFORE_MOVE: &str = "BEFORE YOU MOVE THE MONEY. These coins use the address type of the year this kit was made. Ask whether Bitcoin has a newer address type that is already active. If it has, make your own new wallet with that type, and use that one as your own new wallet below. If it has not, and there is no public warning about Bitcoin's keys, move the money to a wallet of your own, as below. If there is such a warning, get expert help before you sign: signing shows your keys. Never give the expert <plate> or the words from it, and never let the expert type them.";
/// The date block's first words alone.
pub const DATE_HEAD: &str = "WHEN THE DATE HAS COME.";
/// Its first words when the cover also has other parts.
pub const DATE_HEAD_IN: &str = "WHEN THE DATE HAS COME, in <w>.";
/// The date block after its first words, up to step 5. `<open>` is the label of Start's button,
/// `<everything>` Send's tick box.
pub const DATE_STEPS: &str = " 1. Get a signing device and make a new wallet that is only yours, with new words, not those of <plate>. Make it yourself, alone: nobody else may choose, see or hear its words. Write the words on paper and keep that paper where only you can reach it: without them the money is gone when the device breaks. <device>2. <get> 3. Choose \"<open>\" and scan the squares on this page. 4. Test your own new wallet first with a little money from somewhere else: receive it, then spend it. 5. In Refugium Wallet open the wallet, choose Send, tick \"<everything>\", and pay an address of your own new wallet. Never send only a part: what you leave behind can be locked again, often for about a year. ";
/// Steps 6 and 7 of both blocks: the policy, the signature and the sending. `<card>` is the heading
/// of the policy card, `<fee>`, `<build>` and `<save>` are Send's field and buttons. The names on a Coldcard and in Bitcoin Core's window are theirs.
pub const SIGN_AND_SEND: &str = "6. Under \"<fee>\" type how many satoshis you pay for each vB: websites about Bitcoin show the number for today. Press \"<build>\" and read what it shows, then press \"<save>\". Refugium Wallet saves the payment as a file. It does not sign it or send it. On the page of the same wallet, under \"<card>\", save the policy as a file and import it on your signing device. If that device is a Coldcard, it needs EDGE firmware. Then sign the payment there: on a Coldcard, choose Settings, Multisig/Miniscript, the name of that policy, Sign PSBT. 7. Send the signed payment with the program Bitcoin Core: in its File menu choose \"Load PSBT from file…\", then press \"Broadcast Tx\". ";
/// The date block's step 8 alone.
pub const STEP_EIGHT_ALL: &str = "8. Do the same for every wallet named on this page";
/// Step 8 when the cover has other parts.
pub const STEP_EIGHT_DATES: &str = "8. Do the same for every wallet of your date lines (<w>)";
/// The end of step 8.
pub const STEP_EIGHT_END: &str =
    ", and for every line of it that shows money. A line with a later date waits for its own date.";
/// The rest block's first words alone.
pub const REST_HEAD: &str = "WHEN THE MONEY HAS RESTED LONG ENOUGH.";
/// Its first words when the cover also has other parts.
pub const REST_HEAD_IN: &str = "FOR MONEY THAT MUST REST, in <w>.";
/// Steps 1 to 4 of the rest block.
pub const REST_STEPS: &str = " 1. Get a signing device and make a new wallet that is only yours, with new words, not those of <plate>. Make it yourself, alone: nobody else may choose, see or hear its words. Write the words on paper and keep that paper where only you can reach it: without them the money is gone when the device breaks. <device>2. <get> 3. Choose \"<open>\" and scan the squares on this page, to see the money. 4. Test your own new wallet first with a little money from somewhere else: receive it, then spend it. ";
/// Step 5 of the rest block. `<who>` is the question in Send, `<choice>` the answers of
/// [`crate::send::an_heir_whose_money_must_rest`] in quotes, `<everything>` the tick box.
pub const REST_STEP_FIVE: &str = "5. In Refugium Wallet open the wallet and choose Send. Under \"<who>\" choose <choice>. Tick \"<everything>\", and pay an address of your own new wallet. Never send only a part: what you leave behind starts to rest again. ";
/// After the answers of [`REST_STEP_FIVE`] when there is more than one waiting time.
pub const AS_YOUR_LINE_SAYS: &str = ", as your line for that wallet above says";
/// Step 8 of the rest block.
pub const REST_STEP_EIGHT: &str = "8. Do the same for every wallet and every line that shows money which has rested. Sums that have not rested long enough stay where they are. Come back for them.";
/// Every wallet.
pub const CHECK_EVERY: &str = "CHECK EVERY WALLET, EVEN IF ONE IS EMPTY. If all are empty, <owner> may have made you a newer kit. Look for a <thing> with a later date<ask>.";
/// Added to [`CHECK_EVERY`] when names are left.
pub const AND_ASK: &str = ", and ask <names>";
/// CV-20.
pub const CV_20: &str = "This Refugium was opened without its notes, so this page has none behind it. Recover with Refugium Wallet.";

/// CV-21, over the policy.
pub const CV_21: &str = "The policy of <w> for a signing device, for money of epoch <e> (Refugium Wallet shows it as <shown>), printed on <day>. Refugium Wallet saves the same policy as a file, so that nobody has to type it. Money that came in after that day can be in a later epoch: Refugium Wallet has the policy for that too. This is it in print:";

/// Over the squares, under the first.
pub const SQUARES: &str = "Restore scans these. They cannot spend, but they show your balances.";
/// No page: a square cannot be drawn.
pub const NO_SQUARE: &str =
    "The square for <first words of the line> could not be drawn. The page was not made.";
/// No page, and the node is not the reason.
pub const FAILED: &str = "The page could not be made. Nothing was saved. Close the Refugium, open it again and try once more.";

/// Under the table, for copies that go into the same kit.
pub const KIT_BOTH: &str = "This kit holds <seeds>. Whoever finds it whole finds both.";
/// Three or more copies in the kit.
pub const KIT_ALL: &str = "This kit holds <seeds>. Whoever finds it whole finds all of them.";
/// Introduce the original backups before giving their storage advice.
pub const ORIGINAL_BACKUPS: &str = "The following notes describe the original backups. The table above lists the seed plates for this kit.";

/// Over `mr`'s notes.
pub const MR_NOTES: &str = "These notes are from the program mr. You can recover with them alone, without Refugium Wallet.";

/// The plate table's row of a seed plate.
pub const ROW_PLATE: &str = "Plate <n>";
/// What the plate says.
pub const SEED_TITLE: &str = "SEED <L>: DEVICE";
/// What it is.
pub const YOUR_SEED: &str = "your secret seed";
/// A card's row.
pub const ROW_CARD: &str = "Card <n>";
/// What the card says.
pub const CARD_TITLE: &str = "CARD <n>/<m>";
/// The wallet card.
pub const WALLET_CARD: &str = "the wallet card";
/// Another person's key.
pub const PERSON_KEY: &str = "<name>'s key";
/// The key of a person who shares no wallet with this one.
pub const STRANGER_KEY: &str = "<name>'s key. In no wallet of yours, but the card needs it.";
/// The person's own key, on the page only.
pub const THIS_PAGE: &str = "this page";
/// What it is.
pub const OWN_KEY: &str = "your own key";

/// The box page's first paragraph.
pub const BOX_WHAT: &str = "WHAT IS IN THIS BOX. <n>: <list>. The wallet card. <m>.";
/// One plate of the box's list.
pub const BOX_PLATE: &str = "SEED <L>: DEVICE for <name>";
/// One other card.
pub const OTHER_CARD: &str = "1 other card";
/// Several.
pub const OTHER_CARDS: &str = "<m> other cards";
/// Several seeds may grow from a single root.
pub const ROOT_PLATES: &str = "The root plate or plates from which SEED <L> grow.";
/// One root plate.
pub const ROOT_PLATE: &str = "1 root plate, from which SEED <L> grows.";
/// What the box can do.
pub const BOX_CAN: &str = "WHAT IT CAN DO. Whoever has these seed plates can spend: <lines>";
/// After WHAT IT CAN DO, for a seed of the box that has a passphrase.
pub const BOX_PASSPHRASE: &str = " SEED <L> also needs a passphrase, which is not on the plate. Without it a device shows a wrong, empty wallet.";
/// After those, for one seed of the box whose check file had not been read.
pub const BOX_UNCHECKED_ONE: &str = " SEED <L> had not been checked when this page was made. It may also need a passphrase, which is not on the plate. Without it a device shows a wrong, empty wallet.";
/// The same with several such seeds, said once.
pub const BOX_UNCHECKED: &str = " <seeds> had not been checked when this page was made. Each may also need a passphrase, which is not on the plate. Without it a device shows a wrong, empty wallet.";
/// Said to the maker, not printed: one seed of the box is not checked yet.
pub const MAKE_AGAIN_ONE: &str = "Make this page again after <seeds> is checked.";
/// The same with several.
pub const MAKE_AGAIN: &str = "Make this page again after <seeds> are checked.";
/// What it can do when a card is not there.
pub const BOX_CANNOT: &str = "WHAT IT CAN DO. These plates open no wallet by themselves: the card with the key of <names> is not here.";
/// The same with one plate in the box.
pub const BOX_CANNOT_ONE: &str = "WHAT IT CAN DO. This plate opens no wallet by itself: the card with the key of <names> is not here.";
/// Where the others' cards are.
pub const ASK_FOR_IT: &str = " Ask <names> for it.";
/// Where the owner's card is.
pub const LOOK_AMONG: &str = " Look for it among <owner>'s things.";
/// Who holds a kit.
pub const BOX_KITS: &str = "THERE ARE KITS. <names> hold or will hold a kit of their own.";
/// Who holds a kit, when one person does.
pub const BOX_KIT: &str = "THERE ARE KITS. <name> holds or will hold a kit of their own.";
/// The owner's [`PLATE_LOST`].
pub const OWNER_PLATE_LOST: &str = "IF A PLATE IS LOST OR STOLEN. Open the Kits page of Refugium Wallet today and press [This kit is gone].";
/// The owner's [`BEFORE_THEN`].
pub const OWNER_BEFORE_THEN: &str = "BEFORE THEN you can see the money, but your kit cannot move it. If you opened this bag early, the money has not moved. Hide <plate> <where>.";
/// The owner's [`BEFORE_THAT`].
pub const OWNER_BEFORE_THAT: &str = "BEFORE THAT you can see the money, but your kit cannot move it. If you opened this bag early, the money has not moved. Hide <plate> <where>.";
/// The owner's [`NO_STRANGER`].
pub const OWNER_NO_STRANGER: &str = "<warning> Never give, send, photograph or read out <plate> to anybody. The same holds for <whose> words. Whoever asks for them, by phone, by letter or at your door, is a thief, even one who says the bank, the police, a court or the makers of this program sent them.";
/// The owner's [`MOVED_LATER`].
pub const OWNER_MOVED_LATER: &str = "You may have moved a date later. Refugium Wallet shows it.";
/// The owner's [`CHECK_EVERY`].
pub const OWNER_CHECK_EVERY: &str = "CHECK EVERY WALLET, EVEN IF ONE IS EMPTY. If all are empty, you may have made a newer kit. Look for a kit with a later date.";
/// For the one who settles.
pub const BOX_SETTLE: &str = "IF YOU SETTLE THE OWNER'S AFFAIRS. Throw nothing away. Never type a seed plate into a phone, a website or a computer that goes online.";
/// Added when there are co-signers.
pub const BOX_TALK: &str = " Talk to <names> first.";

// Words of refugium-view `kits/cover.rs` (Studio P0, B-18).
pub fn and(a: impl std::fmt::Display, b: impl std::fmt::Display) -> String {
    format!("{a}, and {b}")
}

// Words of refugium-view `kits/page.rs` (Studio P0, B-18).
pub fn exit_code(code: impl std::fmt::Display) -> String {
    format!("exit code {code}")
}
pub const EVERY_WALLET: &str = "every wallet";

/// Additional step for a taproot heir.
pub const TAPROOT_STEP: &str = "For <w> the device must be able to sign a taproot script. Take a Coldcard with the newest EDGE firmware: the steps below are for it. A Ledger, a BitBox02, a Specter DIY or a Krux, each with its newest firmware, can sign such a script too, but none of them can read the policy file of step 6. A Jade cannot sign it. ";
/// Kit cover, head stranger.
pub const HEAD_STRANGER: &str = "NO STRANGER CAN MAKE YOUR KIT WORK SOONER.";
/// Kit cover, head plate.
pub const HEAD_PLATE: &str = "NOBODY NEEDS YOUR PLATE BUT YOU.";
/// Kit cover, head plates.
pub const HEAD_PLATES: &str = "NOBODY NEEDS YOUR PLATES BUT YOU.";
/// Kit cover, plate damaged.
pub const PLATE_DAMAGED: &str = "IF YOU CANNOT READ ALL OF A SEED PLATE. Do not throw it away, and give it to nobody to repair. If the plate has a square code, that code holds the same seed as the ms1 line: one of the two is enough. If a few characters of the ms1 line cannot be read, use the program ms on a computer that never goes online: type ms repair --ms1 - and press Enter, type the line with a ? for each character you cannot read, at most 8, press Enter, then press Ctrl and D. All other characters must be right. Use the line it shows in place of the one on the plate. It warns that the line is not verified: if it is wrong, your device cannot sign, and no money moves.";
/// Kit cover, each sum.
pub const EACH_SUM: &str = " Each sum counts its own <units> from the day it came in. If anyone moves it, its count starts again.";
/// Kit cover, rest date.
pub const REST_DATE: &str = " For <w> the date in your line must have come too.";
/// Kit cover, date clock.
pub const DATE_CLOCK: &str = " If your line gives a day of the month, begin on the day after it: Bitcoin's own clock runs an hour or more behind.";
/// Kit cover, together here.
pub const TOGETHER_HERE: &str = " For <w> you need the others that your line names. Agree with them first which new wallet the money goes to: that is your own new wallet in these steps. One of you does steps 5 and 6 as far as the saved file. Then all of you follow TO SPEND TOGETHER above from its step 2, in place of signing alone.";
/// Kit cover, sign all.
pub const SIGN_ALL: &str = "TO SPEND TOGETHER.";
/// Kit cover, sign in.
pub const SIGN_IN: &str = "TO SPEND TOGETHER, in <w>.";
/// Kit cover, sign start.
pub const SIGN_START: &str = " This is for every line above that needs another person.";
/// Kit cover, sign locked.
pub const SIGN_LOCKED: &str = " If that line has a date or a waiting time, do not begin here: begin with <blocks>, below. It sends you back to step 2.";
/// Kit cover, sign together.
pub const SIGN_TOGETHER: &str = " Each of you keeps your own plate and signs on your own device. Nobody needs the plate or the words of another. 1. One of you opens the wallet in Refugium Wallet, chooses Send, says where the money goes and how much, presses \"<build>\", reads what it shows and presses \"<save>\". 2. Each of you, on the page of the same wallet, under \"<card>\", saves the policy as a file and imports it on your own device. If that device is a Coldcard, it needs EDGE firmware. 3. The one who made the payment tells the others the address and the sum, in person or on a number they already had. Each of you compares them with what your own device shows. If they differ, do not sign. 4. The first signs the file on the device and sends the signed file to the next, who signs it too. E-mail will do: nobody can change where a signed payment goes, but whoever reads it sees the payment. 5. When as many have signed as your line says, the last one sends the payment with the program Bitcoin Core: in its File menu choose \"Load PSBT from file…\", then press \"Broadcast Tx\".";

/// T-LW-60.
pub const LW_60: &str = "For <w>, first choose \"<label>\" under \"Who will sign?\". ";

/// T-LW-64.
pub const LW_64: &str =
    "Never send only a part: others whose time has come can take what you leave behind.";

/// T-LW-66.
pub const LW_66: &str = "Money that came in later can have a later date. Refugium Wallet shows it.";

/// From `kits/cover.rs`.
pub const BLOCKS_OR_DAYS: &str = "blocks or days";
