//! `BUTTON_LABEL` of the Move step (T-VM-06), moved from `refugium-view`'s `variants.rs`.

/// T-VM-06: the button, the crumb part and step 1's title.
pub const BUTTON_LABEL: &str = "Move them into this wallet";

// Words of refugium-view `action/block.rs` (Studio P0, B-18).
pub fn review_the_spending_conditions_for(e_title: impl std::fmt::Display) -> String {
    format!("Review the spending conditions for {e_title}")
}
pub const I_HAVE_REVIEWED_WHEN_MY_HEIRS: &str =
    "I have reviewed when my heirs can spend the refreshed coins.";
pub fn opened_to_your_heirs_at_a(
    p1: impl std::fmt::Display,
    e_title: impl std::fmt::Display,
) -> String {
    format!(
        "{e_title} opened to your heirs at {}. A refresh keeps the coins in {e_title}: it starts each coin's wait again, but your heirs can still spend them at once, before and after the refresh confirms.",
        p1
    )
}
pub fn opened_to_your_heirs_on_a(
    e_title: impl std::fmt::Display,
    date: impl std::fmt::Display,
) -> String {
    format!(
        "{e_title} opened to your heirs on {date}. A refresh keeps the coins in {e_title}: it starts each coin's wait again, but your heirs can still spend them at once, before and after the refresh confirms."
    )
}
pub fn opened_to_your_heirs_at_or(
    p1: impl std::fmt::Display,
    e_title: impl std::fmt::Display,
    date: impl std::fmt::Display,
) -> String {
    format!(
        "{e_title} opened to your heirs at {} or on {date}, whichever came first. A refresh keeps the coins in {e_title}: it starts each coin's wait again, but your heirs can still spend them at once, before and after the refresh confirms.",
        p1
    )
}
pub fn opened_to_your_heirs_on_a_2(
    e_title: impl std::fmt::Display,
    date: impl std::fmt::Display,
) -> String {
    format!(
        "{e_title} opened to your heirs on {date}. A refresh keeps the coins in {e_title}: it starts each coin's wait again, but your heirs can still spend them at once, before and after the refresh confirms."
    )
}
pub const YOUR_HEIRS_CAN_SPEND_THESE_COINS: &str =
    "Your heirs can spend these coins now, and this refresh does not change that";
pub fn opens_to_your_heirs_at_before(
    p1: impl std::fmt::Display,
    e_title: impl std::fmt::Display,
) -> String {
    format!(
        "{e_title} opens to your heirs at {}, before this new wait ends",
        p1
    )
}
pub fn opens_to_your_heirs_at_from(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
    e_title: impl std::fmt::Display,
    days: impl std::fmt::Display,
    wait: impl std::fmt::Display,
) -> String {
    format!(
        "{e_title} opens to your heirs at {}, {days} from now, whatever the wait. A refresh starts each coin's wait of {wait} again, but from {} your heirs can spend these coins, before that wait ends.",
        p1, p2
    )
}
pub fn i_know_my_heir_can_spend(
    p1: impl std::fmt::Display,
    days: impl std::fmt::Display,
) -> String {
    format!(
        "I know my heir can spend this from {}, {days} from now.",
        p1
    )
}
pub fn opens_to_your_heirs_on_before(
    e_title: impl std::fmt::Display,
    date: impl std::fmt::Display,
) -> String {
    format!("{e_title} opens to your heirs on {date}, before this new wait ends")
}
pub fn opens_to_your_heirs_on_whatever(
    e_title: impl std::fmt::Display,
    date: impl std::fmt::Display,
    wait: impl std::fmt::Display,
) -> String {
    format!(
        "{e_title} opens to your heirs on {date}, whatever the wait. A refresh starts each coin's wait of {wait} again, but from that date your heirs can spend these coins, before that wait ends."
    )
}
pub fn i_know_my_heir_can_spend_2(date: impl std::fmt::Display) -> String {
    format!("I know my heir can spend this from {date}.")
}
pub fn opens_to_your_heirs_at_or(
    p1: impl std::fmt::Display,
    e_title: impl std::fmt::Display,
    date: impl std::fmt::Display,
) -> String {
    format!(
        "{e_title} opens to your heirs at {} or on {date}, whichever comes first, before this new wait ends",
        p1
    )
}
pub fn opens_to_your_heirs_at_or_2(
    p1: impl std::fmt::Display,
    e_title: impl std::fmt::Display,
    date: impl std::fmt::Display,
    wait: impl std::fmt::Display,
) -> String {
    format!(
        "{e_title} opens to your heirs at {} or on {date}, whichever comes first, whatever the wait. A refresh starts each coin's wait of {wait} again, but from then your heirs can spend these coins, before that wait ends.",
        p1
    )
}
pub fn i_know_my_heir_can_spend_3(
    p1: impl std::fmt::Display,
    date: impl std::fmt::Display,
) -> String {
    format!(
        "I know my heir can spend this from {} or {date}, whichever comes first.",
        p1
    )
}
pub fn to_keep_these_coins_closed_to(d_title: impl std::fmt::Display) -> String {
    format!(
        "To keep these coins closed to your heirs for a full wait, move them forward to {d_title}, the epoch that suits a deposit today."
    )
}
pub fn move_forward_to_instead(d_title: impl std::fmt::Display) -> String {
    format!("Move forward to {d_title} instead")
}

// Words of refugium-view `action/mod.rs` (Studio P0, B-18).
pub const MOVE_FORWARD: &str = "Move forward";
pub const STEP_1_OF_2_WHAT_CHANGES: &str = "Step 1 of 2: What changes";
pub const STEP_2_OF_2_SAVE_FOR: &str = "Step 2 of 2: Save for signing";
pub const BOX_HEADING: &str = "Signing and sending";
pub const BOX_LINE_1: &str = "When you continue, Refugium saves this transaction as an unsigned PSBT file. Sign it on your signer and send it with your own tools: Refugium Wallet cannot sign or broadcast in this version.";
pub const BOX_LINE_3: &str = "Nothing changes until the transaction is signed and sent.";
pub const BOX_LINE_MOVES: &str = "Nothing moves until the signed transaction is sent and confirms.";
pub const STEP2_LEAD: &str = "Save this transaction as an unsigned PSBT file, then sign it on your signer and send it with your own tools.";
pub const TO_REFRESH_ANYWAY_TYPE_THIS_SENTENCE: &str = "To refresh anyway, type this sentence:";
pub const CONTINUE_TURNS_ON_WHEN_THE_SENTENCE: &str =
    "Continue turns on when the sentence matches.";
pub const CONTINUE_TURNS_ON_WHEN_THE_BOX: &str = "Continue turns on when the box is ticked.";
pub const CANCEL_2: &str = "Cancel";
pub const CONTINUE: &str = "Continue";
pub const CHANGED_TEXT: &str =
    "The chain moved since you opened this screen. Check what changes and confirm again.";
pub const BACK_TO: &str = "Back to ";
pub const BACK_TO_STEP1: &str = "Back to What changes";
pub fn variant_2(epoch: impl std::fmt::Display, slot: impl std::fmt::Display) -> String {
    format!("{epoch} · Variant {slot}")
}
pub fn epoch_in_mr(p1: impl std::fmt::Display, n: impl std::fmt::Display) -> String {
    format!("{} (epoch {n} in mr)", p1)
}
pub fn or_until_s_date_if_that(title: impl std::fmt::Display) -> String {
    format!(", or until {title}'s date if that comes first")
}
pub fn all_of_confirmed_coins_in_this(
    p1: impl std::fmt::Display,
    title: impl std::fmt::Display,
    wait: impl std::fmt::Display,
    tail: impl std::fmt::Display,
) -> String {
    format!(
        "All {} of confirmed coins in this wallet go to a new address of {title}, so every coin starts its wait again: {wait}{tail}.",
        p1
    )
}
pub fn all_of_confirmed_coins_in_this_2(
    p1: impl std::fmt::Display,
    title: impl std::fmt::Display,
) -> String {
    format!(
        "All {} of confirmed coins in this wallet go to a new address of {title}, so each coin's wait starts again.",
        p1
    )
}
pub fn s_coins_are_not_part_of(p1: impl std::fmt::Display) -> String {
    format!(" {}'s coins are not part of this.", p1)
}
pub fn all_of_confirmed_coins_in_this_3(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
) -> String {
    format!(
        "All {} of confirmed coins in this wallet go to a new address of {}.",
        p1, p2
    )
}
pub const YOUR_HEIRS_CAN_SPEND_THESE_COINS_2: &str = " Your heirs can spend these coins now.";

/// A seconds wait cannot be resolved from confirmation counts.
pub const SECONDS_WAIT_UNCERTAIN: &str = " Your heirs may already be able to spend some of these coins. Their wait is measured in seconds.";

/// An unconfirmed refresh has not reset any relative lock yet.
pub const REFRESH_UNCONFIRMED: &str =
    "Until this refresh confirms, your heirs can still spend coins whose wait has ended.";
pub fn your_heirs_can_already_spend_of(p1: impl std::fmt::Display) -> String {
    format!(" Your heirs can already spend {} of these coins.", p1)
}
pub fn not_confirmed_yet_stays_here_once(p1: impl std::fmt::Display) -> String {
    format!(
        "{} not confirmed yet stays here. Once it confirms, do this again for it.",
        p1
    )
}
pub fn it_can_be_signed_only_by(paths: impl std::fmt::Display) -> String {
    format!("It can be signed only by a path that spends at any time: {paths}.")
}
pub fn follows_the_main_wallet_left_no(p1: impl std::fmt::Display) -> String {
    format!("follows the Main wallet: {} left, no stack marks", p1)
}
pub fn the_network_fee_at_this_rate(p1: impl std::fmt::Display) -> String {
    format!(
        "The network fee at this rate, about {}, is as much as these coins hold. Lower the fee rate, or leave them where they are.",
        p1
    )
}
pub fn receive_descriptor_of(short: impl std::fmt::Display) -> String {
    format!("Receive descriptor of {short}")
}
pub fn label_of_2(short: impl std::fmt::Display) -> String {
    format!("Label of {short}")
}
pub fn it_can_be_signed_only_by_2(paths: impl std::fmt::Display) -> String {
    format!("It can be signed only by a path that spends at any time: {paths}.")
}

// Words of refugium-view `action/picture.rs` (Studio P0, B-18).
pub const DETAILS: &str = "Details";
pub const SAME_WALLET: &str = "Same wallet";
pub const FEE_LATER: &str = "Shown at the next step";
pub fn or_at_or_on_if_either(b: impl std::fmt::Display, c: impl std::fmt::Display) -> String {
    format!("or at {b} or on {c}, if either comes first")
}
pub fn or_on_s_date_if_that(e: impl std::fmt::Display) -> String {
    format!("or on {e}'s date if that comes first")
}
pub fn or_on_if_that_comes_first(c: impl std::fmt::Display) -> String {
    format!("or on {c} if that comes first")
}
pub fn or_on_s_date_if_that_2(e: impl std::fmt::Display, c: impl std::fmt::Display) -> String {
    format!("or on {e}'s date, {c}, if that comes first")
}
pub fn now_ends_2(p1: impl std::fmt::Display) -> String {
    format!("now ends {}", p1)
}
pub fn will_end_2(p1: impl std::fmt::Display) -> String {
    format!("will end {}", p1)
}
pub fn of_months_left(of: impl std::fmt::Display) -> String {
    format!("of {of} months left")
}
pub fn of_months_left_2(of: impl std::fmt::Display) -> String {
    format!("of {of} months left")
}
pub fn opens_to_your_heirs_at(p1: impl std::fmt::Display) -> String {
    format!("Opens to your heirs at {}", p1)
}
pub fn in_2(wait: impl std::fmt::Display) -> String {
    format!(": in {wait}")
}
pub fn opens_to_your_heirs_at_2(p1: impl std::fmt::Display) -> String {
    format!("Opens to your heirs at {}", p1)
}
pub fn calendar_date_2(date: impl std::fmt::Display) -> String {
    format!("Calendar date · {date}")
}
pub const BEFORE_OLDEST_COINS: &str = "Before, oldest coins";
pub const AFTER_EVERY_COIN: &str = "After, every coin";
pub fn before_in(p1: impl std::fmt::Display) -> String {
    format!("Before, in {}", p1)
}
pub fn before_in_2(p1: impl std::fmt::Display) -> String {
    format!("Before, in {}", p1)
}
pub const INTO: &str = "Into";
pub fn after_in(p1: impl std::fmt::Display) -> String {
    format!("After, in {}", p1)
}
pub fn minus_the_network_fee(p1: impl std::fmt::Display) -> String {
    format!("{} minus the network fee", p1)
}
pub fn minus_about(p1: impl std::fmt::Display, p2: impl std::fmt::Display) -> String {
    format!("{} minus about {}", p1, p2)
}
pub const NETWORK_FEE_PAID_FROM_THESE_COINS: &str = "Network fee, paid from these coins";
pub const W_1_DEPOSIT: &str = "1 deposit";
pub fn coins_refreshed(deposits: impl std::fmt::Display) -> String {
    format!("Coins refreshed, {deposits}")
}
pub const STAYS_IN_THIS_WALLET: &str = "Stays in this wallet";
pub fn now_opened_at(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
    a: impl std::fmt::Display,
) -> String {
    format!("now: {} opened at {}, {a}", p1, p2)
}
pub fn now_opened_at_2(p1: impl std::fmt::Display, p2: impl std::fmt::Display) -> String {
    format!("now: {} opened at {}", p1, p2)
}
/// The same row for a path open by its calendar date while the epoch's height is ahead.
pub fn now_opened_on(p1: impl std::fmt::Display, date: impl std::fmt::Display) -> String {
    format!("now: {} opened on {}", p1, date)
}
pub fn from_now(p1: impl std::fmt::Display) -> String {
    format!("{} from now,", p1)
}
pub fn your_deposits_become_1_with_one(p1: impl std::fmt::Display) -> String {
    format!("Your {} deposits become 1, with one wait", p1)
}
pub fn coins_moved_from(p1: impl std::fmt::Display) -> String {
    format!("Coins moved, from {}", p1)
}
pub fn arrives_in(p1: impl std::fmt::Display) -> String {
    format!("Arrives in {}", p1)
}
pub const EMPTY_2: &str = "Empty";

// Words of refugium-view `app.rs` (Studio P0, B-18).
pub fn continue_to_2(p1: impl std::fmt::Display, p2: impl std::fmt::Display) -> String {
    format!("Continue to {}, {}", p1, p2)
}
pub fn continue_to_3(p1: impl std::fmt::Display) -> String {
    format!("Continue to {}", p1)
}

// Words of refugium-view `bin/mr-finalize-sitting.rs` (Studio P0, B-18).
pub const PUBLIC_REQUEST_IS_TOO_LARGE: &str = "Public request is too large.";
pub const INVALID_PUBLIC_REQUEST: &str = "Invalid public request.";
pub const UNSUPPORTED_OFFLINE_WALLET_NETWORK: &str = "Unsupported offline wallet network.";
pub const WALLET_NETWORK_MISMATCH: &str = "Wallet network mismatch.";
pub const INVALID_PUBLIC_HANDBACK_FIELD: &str = "Invalid public handback field.";

// Words of refugium-view `field_guard.rs` (Studio P0, B-18).
pub const SEED_RULE_TEXT: &str = "This looks like seed words. Refugium Wallet never takes cold seeds here. If these are the words of one of your cold seeds, treat that seed as exposed: before any deposit, make a new seed for its seat; if the Refugium holds coins, plan a move (Recovery manual).";
/// RS-04 (kits slice 1 spec section 11).
pub const PRIVATE_KEY_TEXT: &str = "This is a private key. Refugium Wallet never takes one, and nothing was kept. If it comes from one of your seeds, treat that seed as exposed: before any deposit, make a new seed for its seat; if the Refugium holds coins, plan a move (Recovery manual).";
pub const SEED_BACKUP_LINE: &str =
    "That is a seed backup. Treat that seed as exposed, and never scan it here.";
pub fn this_is_longer_than_this_field(p1: impl std::fmt::Display) -> String {
    format!(
        "This is longer than this field takes: at most {} characters. \
The field was cleared; nothing of it was kept.",
        p1
    )
}

// Words of refugium-view `mr_panel.rs` (Studio P0, B-18).
pub const WHAT_MR_PRINTED: &str = "What mr printed";
pub const MR_IS_WORKING_THIS_CAN_TAKE: &str = "mr is working. This can take a minute.";
pub const MR_REFUSED_CORRECT_WHAT_ITS_TEXT: &str =
    "mr refused: correct what its text names, then try again.";
pub const REFUGIUM_WALLET_BUILT_A_REQUEST_THAT: &str = "Refugium Wallet built a request that mr refuses as a usage error. This is a bug in Refugium Wallet; nothing was saved.";
pub const INTERNAL_TEXT: &str = "mr stopped on an internal error. This is a bug in mr, not in what you gave it; nothing was saved.";
pub const COPY_ALL_2: &str = "Copy all";
pub const KEYS_IS_THE_FIELD_KEY_PLATE: &str = "`--keys` is the field Key plate.";
pub const KEYS_IS_THE_KEY_RECORD_FIELD: &str =
    "`--keys` is the Key record field of each seat at step 3.";
pub const KEYS_IN_THE_KIT_NOTES_THE: &str = "`--keys` (in the kit notes): the mk1 plates or key records each holder gives `mr` \
             at their own kit.";
pub const KEYS_IS_THE_FIELD_PLATES_AND: &str = "`--keys` is the field Plates and key records.";
pub const SEAT_CHECK_CREATE_DOES_NOT_ASK: &str = "`--seat-check`: Create does not ask for it.";
pub const SEAT_CHECK_IN_THE_KIT_NOTES: &str = "`--seat-check` (in the kit notes): the seat-check values each holder's kit notes \
             give.";
pub const SEAT_CHECK_IS_THE_FIELD_SEAT: &str = "`--seat-check` is the field Seat checks.";
pub const DIGEST_CREATE_DOES_NOT_ASK_FOR: &str = "`--digest`: Create does not ask for it.";
pub const DIGEST_IN_THE_KIT_NOTES_THIS: &str =
    "`--digest` (in the kit notes): this Refugium's digest, shown above as Refugium digest.";
pub const DIGEST_IS_THE_FIELD_REFUGIUM_DIGEST: &str = "`--digest` is the field Refugium digest.";
pub const SET_ID_IN_THE_KIT_NOTES: &str =
    "`--set-id` (in the kit notes): this Refugium's set id, shown above as Set id.";
pub const SET_ID_THIS_VERSION_DOES_NOT: &str = "`--set-id`: this version does not ask for it.";
pub const SEEDS_IN_THE_KIT_NOTES_A: &str = "`--seeds` (in the kit notes): a check each holder runs with `mr` on their own offline computer, typing their own seed at its seeds prompt (`--seeds -`), never on the command line. Refugium Wallet does not run it and cannot (D13). It must pass before the first deposit.";
pub const SEEDS_REFUGIUM_WALLET_NEVER_TAKES_A: &str = "`--seeds`: Refugium Wallet never takes a seed on this computer (D13); give the seat's mk1 plate instead.";
pub const SEEDS_REFUGIUM_WALLET_NEVER_TAKES_A_2: &str = "`--seeds`: Refugium Wallet never takes a seed on this computer (D13); give the seat's mk1 plate or key record instead.";
pub const MR_REPAIR_NOT_PART_OF_THIS: &str = "`mr repair`: not part of this version: re-read the string from the steel and type \
             it again.";

// Words of refugium-view `node.rs` (Studio P0, B-18).
pub const NO_NODE_SET_UP: &str = "No node set up";
pub const NODE_NOT_REACHABLE: &str = "Node not reachable";
pub fn synced_block(p1: impl std::fmt::Display) -> String {
    format!("Synced · block {}", p1)
}

// Words of refugium-view `profile.rs` (Studio P0, B-18).
pub fn testnet_2(p1: impl std::fmt::Display) -> String {
    format!("Testnet · {}", p1)
}
pub const TESTNET_CHAIN_NOT_BOUND_YET: &str = "Testnet · chain not bound yet";
pub fn your_node_is_core_this_profile(version: impl std::fmt::Display) -> String {
    format!(
        "Your node is Core {version}: this profile uses testnet3, which Bitcoin Core 28.0 \
             deprecated."
    )
}

// Words of refugium-view `variants.rs` (Studio P0, B-18).
pub const END_LATER: &str = ": they open to your heirs later than they do now.";
pub const END_SOONER: &str = ": they open to your heirs sooner than they do now.";
pub const NOTHING_MOVES_UNTIL_THE_SIGNED_TRANSACTION: &str =
    "Nothing moves until the signed transaction is sent and confirms.";
pub const INTO_2: &str = "Into";
pub const MAIN_WALLET_2: &str = "Main wallet";
pub const AFTER_IN_THE_MAIN_WALLET: &str = "After, in the Main wallet";
pub const ARRIVES_IN_THE_MAIN_WALLET: &str = "Arrives in the Main wallet";
pub fn when_you_continue_refugium_saves_this(vshort: impl std::fmt::Display) -> String {
    format!(
        "When you continue, Refugium saves this transaction as an unsigned PSBT file. This computer's wallet needs {vshort}'s descriptor to spend these coins: Refugium added it from your seed phrases and Refugium plate when it set up this wallet. Sign the PSBT on your signer and send it with your own tools: Refugium Wallet cannot sign or broadcast in this version."
    )
}
pub fn your_signer_needs_s_policy_registered(vshort: impl std::fmt::Display) -> String {
    format!("Your signer needs {vshort}'s policy registered before it signs this.")
}
pub const CANNOT_TELL_HEAD: &str = "Review when your heirs could spend coins moved into <E>";
pub const COINS_MOVED_FROM: &str = "Coins moved, from ";
pub const CONTINUE_TURNS_ON_WHEN_THE_FEE: &str =
    "Continue turns on when the fee is below the amount.";
pub const REFUGIUM_WALLET_BUILT_A_TRANSACTION_THAT: &str = "Refugium Wallet built a transaction that does not match what this screen shows, so it did not keep it. Nothing was saved.";
pub fn holds_no_confirmed_coins_to_move(p1: impl std::fmt::Display) -> String {
    format!(
        "{} holds no confirmed coins to move now. Press Recheck balance on the wallet screen to read again.",
        p1
    )
}
pub const TO_MOVE_THEM_ANYWAY_TYPE_THIS: &str = "To move them anyway, type this sentence:";
pub const I_HAVE_REVIEWED_WHEN_MY_HEIRS_2: &str =
    "I have reviewed when my heirs could spend the moved coins";
pub const CANNOT_TELL_BODY: &str = "Refugium cannot determine the exact opening from these locks. Your heirs may be able to spend the coins as soon as the move confirms.";
pub const CANNOT_TELL_TICK: &str = "I understand this move could give my heirs access sooner.";
pub const REFUGIUM_CANNOT_TELL_WHEN_THESE_COINS: &str =
    "Refugium cannot tell when these coins open to your heirs.";
pub fn holds_no_confirmed_coins_to_move_2(p1: impl std::fmt::Display) -> String {
    format!("{} holds no confirmed coins to move yet.", p1)
}
pub fn variant_3(slot: impl std::fmt::Display) -> String {
    format!("Variant {slot}")
}
pub fn variant_4(p1: impl std::fmt::Display, slot: impl std::fmt::Display) -> String {
    format!("Variant {slot}, {}", p1)
}
pub fn variant_no_wait(slot: impl std::fmt::Display) -> String {
    format!("Variant {slot}, no wait")
}
pub const PRE_WAIT: &str = "A variant is a copy of this wallet with a different wait. ";
pub const A_FUTURE_VERSION_SHOWS_EACH_VARIANT: &str =
    "A future version shows each variant as its own wallet.";
pub fn the_dashboard_counts_them_in_s(
    e: impl std::fmt::Display,
    sum: impl std::fmt::Display,
    post: impl std::fmt::Display,
) -> String {
    format!(
        "The dashboard counts them in {e}'s {sum}. {POST}",
        POST = post
    )
}
pub fn in_is_not_confirmed_yet_and(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
) -> String {
    format!(
        "{} in {} is not confirmed yet and stays there. Once it confirms, move it too.",
        p1, p2
    )
}
pub fn this_epoch_also_holds_in_which(
    p1: impl std::fmt::Display,
    name: impl std::fmt::Display,
) -> String {
    format!(
        "This epoch also holds {} in {name}, which this version does not show",
        p1
    )
}
pub fn this_one_has_no_wait_your(
    p1: impl std::fmt::Display,
    pre_wait: impl std::fmt::Display,
) -> String {
    format!(
        "{PRE_WAIT}This one has no wait: your heirs can spend its coins now. {}",
        p1,
        PRE_WAIT = pre_wait
    )
}
pub fn this_ones_wait_has_ended_your(
    p1: impl std::fmt::Display,
    pre_wait: impl std::fmt::Display,
) -> String {
    format!(
        "{PRE_WAIT}This one's wait has ended: your heirs can spend its coins now. {}",
        p1,
        PRE_WAIT = pre_wait
    )
}
pub fn its_coins_are_not_confirmed_yet(
    p1: impl std::fmt::Display,
    pre_wait: impl std::fmt::Display,
) -> String {
    format!(
        "{PRE_WAIT}Its coins are not confirmed yet. {}",
        p1,
        PRE_WAIT = pre_wait
    )
}
pub const BEFORE_ANY_COINS_HERE: &str = ", before any coins here";
pub fn this_one_waits_not_its_coins(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
    p3: impl std::fmt::Display,
    p4: impl std::fmt::Display,
    p5: impl std::fmt::Display,
    pre_wait: impl std::fmt::Display,
    clause: impl std::fmt::Display,
) -> String {
    format!(
        "{PRE_WAIT}This one waits {}, not {}: its coins have {} left and open to your heirs at {}{clause}. {}",
        p1,
        p2,
        p3,
        p4,
        p5,
        PRE_WAIT = pre_wait
    )
}
pub fn a_variant_is_a_copy_of(p1: impl std::fmt::Display) -> String {
    format!(
        "A variant is a copy of this wallet with other locks, so its coins may open to your heirs at another time than the coins here. {}",
        p1
    )
}
pub fn in_with_a_variant(sum: impl std::fmt::Display, e_title: impl std::fmt::Display) -> String {
    format!("{sum} in {e_title} with a variant")
}
pub fn in_with_variants(sum: impl std::fmt::Display, e_title: impl std::fmt::Display) -> String {
    format!("{sum} in {e_title} with variants")
}
pub fn at_from_now(base: impl std::fmt::Display, d: impl std::fmt::Display) -> String {
    format!("at {base}, {d} from now")
}
pub fn or_on_whichever_comes_first(
    p1: impl std::fmt::Display,
    date: impl std::fmt::Display,
) -> String {
    format!("{}, or on {date}, whichever comes first", p1)
}
pub fn the_in_moves_into_this_main(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
) -> String {
    format!("The {} in {} moves into this Main wallet.", p1, p2)
}
pub fn has_opened_to_your_heirs_so(
    head: impl std::fmt::Display,
    e_title: impl std::fmt::Display,
) -> String {
    format!(
        "{head} {e_title} has opened to your heirs, so they can spend these coins as soon as the move confirms."
    )
}
pub fn after_it_those_coins_wait_this(
    p1: impl std::fmt::Display,
    head: impl std::fmt::Display,
    e_title: impl std::fmt::Display,
) -> String {
    format!(
        "{head} After it, those coins wait this wallet's {}, or until {e_title}'s date if that comes first",
        p1
    )
}
pub fn after_it_those_coins_wait_this_2(
    p1: impl std::fmt::Display,
    head: impl std::fmt::Display,
) -> String {
    format!("{head} After it, those coins wait this wallet's {}", p1)
}
pub fn after_it_those_coins_open_to(head: impl std::fmt::Display) -> String {
    format!("{head} After it, those coins open to your heirs with this wallet's coins")
}
pub fn they_open_to_your_heirs(a: impl std::fmt::Display) -> String {
    format!(": they open to your heirs {a}.")
}
pub fn they_open_to_your_heirs_no(p1: impl std::fmt::Display) -> String {
    format!(
        ": they open to your heirs no sooner than they do now, at {}.",
        p1
    )
}
pub fn some_of_them_open_to_your(p1: impl std::fmt::Display) -> String {
    format!(
        ": some of them open to your heirs sooner than they do now, at {}.",
        p1
    )
}
pub fn i_know_my_heir_can_spend_7(p1: impl std::fmt::Display, d: impl std::fmt::Display) -> String {
    format!("I know my heir can spend this from {}, {d} from now.", p1)
}
pub fn i_know_my_heir_can_spend_8(p1: impl std::fmt::Display) -> String {
    format!("I know my heir can spend this from {}.", p1)
}
pub fn i_know_my_heir_can_spend_9(
    p1: impl std::fmt::Display,
    date: impl std::fmt::Display,
) -> String {
    format!(
        "I know my heir can spend this from {} or {date}, whichever comes first.",
        p1
    )
}
pub fn i_know_my_heir_can_spend_10(date: impl std::fmt::Display) -> String {
    format!("I know my heir can spend this from {date}.")
}
pub fn these_coins_open_to_your_heirs(p1: impl std::fmt::Display) -> String {
    format!("these coins open to your heirs at {}", p1)
}
pub fn your_oldest_coin_opens_to_your(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
) -> String {
    format!(
        "your oldest coin opens to your heirs at {} and your newest at {}",
        p1, p2
    )
}
pub fn review_the_spending_conditions_for_2(e_title: impl std::fmt::Display) -> String {
    format!("Review the spending conditions for {e_title}")
}
pub fn the_moved_coins_open_to_your(when: impl std::fmt::Display) -> String {
    format!("The moved coins open to your heirs {when}.")
}
pub const I_HAVE_REVIEWED_WHEN_MY_HEIRS_3: &str =
    "I have reviewed when my heirs can spend the moved coins.";
pub fn while_in_they_open_at(p1: impl std::fmt::Display, vs: impl std::fmt::Display) -> String {
    format!(", while in {vs} they open at {}", p1)
}
pub fn at_or_on_whichever_came_first(
    p1: impl std::fmt::Display,
    d: impl std::fmt::Display,
) -> String {
    format!("at {} or on {d}, whichever came first", p1)
}
pub fn opened_to_your_heirs_moved_into(
    e_title: impl std::fmt::Display,
    wh: impl std::fmt::Display,
    bracket: impl std::fmt::Display,
) -> String {
    format!(
        "{e_title} opened to your heirs {wh}. Moved into this wallet, these coins are under that date: your heirs can spend them as soon as the move confirms{bracket}."
    )
}
pub fn moved_into_this_wallet_your_heirs(bracket: impl std::fmt::Display) -> String {
    format!(
        "Moved into this wallet, your heirs can spend these coins as soon as the move confirms{bracket}."
    )
}
pub fn has_opened_to_your_heirs_they(e_title: impl std::fmt::Display) -> String {
    format!(
        "{e_title} has opened to your heirs: they can spend these coins as soon as this move confirms"
    )
}
pub fn opens_to_your_heirs_at_from_3(
    p1: impl std::fmt::Display,
    e_title: impl std::fmt::Display,
    d: impl std::fmt::Display,
) -> String {
    format!(
        "{e_title} opens to your heirs at {}, {d} from now, whatever the wait.",
        p1
    )
}
pub fn opens_to_your_heirs_on_whatever_2(
    e_title: impl std::fmt::Display,
    d: impl std::fmt::Display,
) -> String {
    format!("{e_title} opens to your heirs on {d}, whatever the wait.")
}
pub fn opens_to_your_heirs_at_or_4(
    p1: impl std::fmt::Display,
    e_title: impl std::fmt::Display,
    d: impl std::fmt::Display,
) -> String {
    format!(
        "{e_title} opens to your heirs at {} or on {d}, whichever comes first, whatever the wait.",
        p1
    )
}
pub fn sooner_than_in_at(p1: impl std::fmt::Display, vs: impl std::fmt::Display) -> String {
    format!(", sooner than in {vs}, at {}", p1)
}
pub fn moved_into_this_wallet_these_coins(
    after: impl std::fmt::Display,
    bracket: impl std::fmt::Display,
) -> String {
    format!("Moved into this wallet, these coins open to your heirs {after}{bracket}.")
}
pub fn these_coins_open_to_your_heirs_2(
    after: impl std::fmt::Display,
    e_title: impl std::fmt::Display,
) -> String {
    format!("These coins open to your heirs {after}, once moved into {e_title}")
}
pub fn from_now_2(d: impl std::fmt::Display) -> String {
    format!(", {d} from now")
}
pub fn these_coins_open_to_your_heirs_3(
    e_title: impl std::fmt::Display,
    hd: impl std::fmt::Display,
    days: impl std::fmt::Display,
) -> String {
    format!("These coins open to your heirs sooner once moved into {e_title}: from {hd}{days}")
}
pub fn in_moved_into_this_wallet_they(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
    vs: impl std::fmt::Display,
) -> String {
    format!(
        "In {vs} {}. Moved into this wallet, they all open to your heirs at {}, so some or all of them open sooner than they do now.",
        p1, p2
    )
}
pub fn refugium_cannot_tell_when_the_coins(
    vs: impl std::fmt::Display,
    after: impl std::fmt::Display,
) -> String {
    format!(
        "Refugium cannot tell when the coins in {vs} open to your heirs, so it cannot tell whether this move opens them sooner. Moved into this wallet, these coins open to your heirs {after}."
    )
}
pub fn refugium_cannot_turn_s_date_into(
    p1: impl std::fmt::Display,
    e_title: impl std::fmt::Display,
    vs: impl std::fmt::Display,
    after: impl std::fmt::Display,
) -> String {
    format!(
        "Refugium cannot turn {e_title}'s date into a block height, so it cannot tell whether this move opens these coins sooner. In {vs} {}. Moved into this wallet, these coins open to your heirs {after}.",
        p1
    )
}
pub fn moved_into_these_coins_open_to(
    e_title: impl std::fmt::Display,
    after: impl std::fmt::Display,
) -> String {
    format!(
        "Moved into {e_title}, these coins open to your heirs {after}, which may be sooner than they do now"
    )
}

pub const MR_SITTING_IS_OLDER_THAN_THE_FINALIZER: &str = "The mr-sitting on this computer is older than its mr-finalize-sitting and cannot run this approval. No seed was made. Install the current mr-sitting and mr-finalize-sitting together, and start this sitting again with the same approval.";
// The format string of an `eprintln!` of refugium-view `bin/mr-finalize-sitting.rs` (B-18).
pub fn finalizer_worker_failed() {
    eprintln!("Finalizer worker failed.");
}

/// From `local/core.rs`.
pub const LOCAL_METHOD_UNSUPPORTED: &str = "Refugium Wallet does not answer this";

/// From `local/core.rs`.
pub const LOCAL_ADDRESS_LOST: &str = "Refugium Wallet lost an address of this Refugium";

/// From `local/core.rs`.
pub const LOCAL_INVALID_REPLY: &str = "Refugium Wallet made no JSON";

/// From `local/core.rs`.
pub const LOCAL_COIN_BLOCK_MISMATCH: &str = "gettxout does not agree with the block it is in";

/// From `local/core.rs`.
pub const LOCAL_NEW_BLOCKS: &str = "new blocks came in while they were read; try again";

/// From `local/core.rs`.
pub const LOCAL_RESTART_RESTORE: &str =
    "the chain changed too far back; open Restore, step 6, and press Read the chain again";

/// From `local/core.rs`.
pub const LOCAL_CLOSED: &str = "this Refugium was closed";

/// From `local/core.rs`.
pub const LOCAL_TIP_BEHIND: &str = "this node has fewer blocks than this Refugium was last read at, or than its start; \
             wait until it has caught up";

/// From `local/core.rs`.
pub fn local_unreadable_reply(method: impl std::fmt::Display) -> String {
    format!("{} gave an answer Refugium Wallet cannot read", method)
}

/// From `local/fund.rs`.
pub fn local_coin_disagreement(name: &str) -> String {
    format!("Bitcoin Core and Refugium Wallet do not agree on the coin {name}")
}

/// From `local/fund.rs`.
pub fn local_outpoint_disagreement(
    txid: impl std::fmt::Display,
    vout: impl std::fmt::Display,
) -> String {
    format!(
        "Bitcoin Core and Refugium Wallet do not agree on the coin {}:{}",
        txid, vout
    )
}

/// From `local/fund.rs`.
pub fn local_coin_unavailable(name: &str) -> String {
    format!("The coin {name} cannot be spent now")
}

/// From `local/fund.rs`.
pub const LOCAL_MAXIMUM_FEE: &str = "The fee is above the most this program pays, 10,000,000 sats";

/// From `local/fund.rs`.
pub const LOCAL_NO_CHANGE_ADDRESS: &str = "This payment has no address for the change";

/// From `local/fund.rs`.
pub const LOCAL_UNKNOWN_COIN_SIZE: &str = "This version cannot size this kind of coin";

/// From `local/fund.rs`.
pub const LOCAL_ONE_RECIPIENT: &str = "This version pays one recipient";

/// From `local/fund.rs`.
pub const LOCAL_INCOMPLETE_PSBT: &str = "utxoupdatepsbt gave an incomplete PSBT";
