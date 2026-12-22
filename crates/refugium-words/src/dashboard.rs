//! Words moved out of `refugium-view`'s `dashboard/texts.rs` (SP-2.2: the items that follow the move rule).

/// UI §7 D-1: the spending wallet's note.
pub const SPENDING_NOTE: &str = "kept on this online computer: hold small amounts only";

/// UI §7 "Send from the spending wallet": shown with a typed or pasted destination.
pub const SEND_CHECK: &str = "check it on the receiver's own screen";

/// UI §7 "Send from the spending wallet": the limit, stated plainly.
pub const SEND_LIMIT: &str =
    "this computer cannot protect a payment from itself; keep only small amounts here";

/// UI §7: the compromise flow's entry on the spending wallet.
pub const LOST_OR_COMPROMISED: &str = "This computer was lost or compromised";

/// UI §7 "The waypoint is watched": D-1's line for a waypoint.
pub const WAYPOINT_NOTE: &str = "Waypoint: heirs cannot find this";

/// UI §7 D-3 (Brian 2026-12-04, option 1): an epoch column's own line for a path
/// that can spend its coins before the epoch's own lock; `when` is a height with
/// mr's date band.
pub fn earlier_deadline(who: &str, when: &str) -> String {
    format!("{who} can spend from {when}")
}

/// UI §7 "Move coins": the action that opens the move procedure.
pub const PLAN_THE_MOVE: &str = "Plan the move";

/// UI §7 "Hot-balance ceiling": D-2's item above the ceiling.
pub const MOVE_EXCESS: &str = "Move the excess to cold";

/// UI §11 "Reminders": D-2's item for a deposit on a relative-lock member.
pub const ADD_DEADLINE: &str = "Add this deposit's deadline to your calendar";

/// UI §12: D-5 for a setup opened from its plates.
pub const SIGNERS_UNKNOWN: &str = "unknown, re-check your signers";

/// UI §8.2 / §7 Receive: the move to a new setup, a refusal's last way out.
pub const MOVE_TO_NEW_SETUP: &str = "Move to a new setup";

/// UI §7 Receive: "Register this member" (the step 8 flow) when the chosen
/// member is not registered on a quorum of signers.
pub const REGISTER_MEMBER: &str = "Register this member";

/// UI §7 Receive: "Show on signer" before any copy.
pub const SHOW_ON_SIGNER: &str = "Show on signer";

/// UI §10.3: on the next start after a send, what to check. The spec's clause
/// ("after a send, look up the transaction on the node before sending again"),
/// as one sentence. The plan (A4, P-21) calls the final words the UI owner's
/// next-start text: pending U0 for anything beyond the clause.
pub const NEXT_START_AFTER_SEND: &str =
    "After a send, look up the transaction on the node before sending again.";

/// UI §7 Receive: the way out while a holder's sitting is outstanding.
pub fn holder_way_out(holder: &str) -> String {
    format!(
        "If {holder} cannot run their sitting: retire this setup and create it again (Recovery manual)"
    )
}

/// UI §7 D-4: an ms1 plate is re-checked only in a sitting.
pub fn check_in_sitting(letter: char) -> String {
    format!("Check plate {letter} in a sitting")
}

/// UI §7 D-4: a plate in another kit, in a neutral style.
pub fn held_by(kit: &str) -> String {
    format!("verified at creation, held by {kit}")
}

/// UI §7 "The waypoint is watched": D-2's amber item.
pub fn waypoint_move(amount: &str, new_setup: &str) -> String {
    format!("Move {amount} from the waypoint into {new_setup}")
}

/// Pending U0: the kicker over the dashboard while it is fed from fixtures.
pub const STAND_IN_KICKER: &str = "OVERVIEW · SAMPLE DATA";

/// Pending U0: the dashboard's heading (the approved mockup's words).
pub const HEADING: &str = "Where your bitcoin rests";

/// Pending U0: the D-1 total card's caption.
pub const TOTAL: &str = "Total";

/// Pending U0: shown when the profile has no setup yet.
pub const NO_SETUPS: &str = "No setup in this profile yet. A new setup starts here.";

/// Pending U0: the lead time line of a setup's horizon (UI §7 "Lead time").
pub fn lead_line(days: u32) -> String {
    format!("Lead time {days} days")
}

/// Pending U0: D-2's item while a holder's closing sitting is outstanding
/// (UI §8.1: "D-2 shows an outstanding one").
pub fn holder_sitting_outstanding(holder: &str, setup: &str) -> String {
    format!("{holder}'s closing sitting is outstanding for {setup}")
}

/// Pending U0: Receive's disabled reason while a holder's sitting is outstanding
/// (UI §7 Receive: "step 9's disabled reason, naming the holder").
pub fn receive_waits_for(holder: &str) -> String {
    format!("Receive opens after {holder}'s closing sitting (step 9).")
}

/// Pending U0: D-2's item for a signer gap (UI §7 D-5).
pub fn signer_gap(setup: &str) -> String {
    format!("The next member of {setup} is registered on fewer signers than its quorum needs")
}

/// Pending U0: D-2's item for a plate re-check the user scheduled.
pub fn plate_recheck(plate: &str) -> String {
    format!("Re-check {plate}: the interval you set has passed")
}

/// Pending U0: the ceiling and balance beside the spending wallet's Receive
/// (UI §7 "Hot-balance ceiling").
pub fn ceiling_line(ceiling: &str, balance: &str) -> String {
    format!("Ceiling {ceiling} · balance {balance}")
}

/// Pending U0: the pending-broadcast lookup, while the node has not answered.
pub const LOOKUP_WAITING: &str =
    "Looking the transaction up on your node. Sending waits for its answer.";

/// Pending U0: the pending-broadcast lookup, the node has the transaction.
pub const LOOKUP_FOUND: &str = "Your node has this transaction.";

/// Pending U0: the pending-broadcast lookup, the node does not have it.
pub const LOOKUP_NOT_FOUND: &str = "Your node does not have this transaction.";

/// Pending U0: why the spending wallet's Receive is not open yet (UI §8.1:
/// "opens only after step 9's spending tick").
pub const SPENDING_RECEIVE_NOT_YET: &str = "Receive opens after step 9's spending tick.";

/// Pending U0: Receive on a setup opened from its plates, before the first
/// hand-out (UI §7 Receive: "Receive asks for the lines before the first
/// hand-out after a restore").
pub const CONSENT_LINES_ASK: &str = "Before the first address after a restore, enter the consent lines from the creator's kit notes.";

/// Pending U0: an open member's hand-out (UI §10.2: "an explicit confirmation
/// in Advanced, showing which keys can spend and when").
pub const OPEN_MEMBER: &str = "This member is open: the keys below can spend it sooner than slot 0's. Its address is handed out only after you confirm, in Advanced.";

/// Pending U0: the confirmation's button.
pub const CONFIRM_OPEN_MEMBER: &str = "Confirm and show on signer (Advanced)";

/// Pending U0: the longest-lead offer under a window refusal (UI §7 Receive).
pub fn longest_lead_offer(days: u32) -> String {
    format!("mr found an address at a lead of {days} days; its lines are below.")
}

/// Pending U0: taking the longest-lead offer.
pub fn use_longest_lead(days: u32) -> String {
    format!("Use the address at {days} days")
}

/// Pending U0: Receive on a compromised setup after step (0) (UI §7).
pub const SETUP_RECEIVE_STOPPED: &str =
    "Receiving stopped: a seat of this setup is held by a lost or compromised hot child.";

/// Pending U0: Receive on a retired setup (UI §8.2: it "leaves Receive").
pub const SETUP_RETIRED: &str =
    "Retired: this setup keeps its plates and its watch, and receives nothing.";

/// Pending U0: a plate in a sealed bag (UI §9).
pub const IN_SEALED_BAG: &str = "in a sealed bag";

/// Pending U0: the spending wallet's Receive button.
pub const SPENDING_RECEIVE_BUTTON: &str = "Receive to the spending wallet";

/// Pending U0: the spending wallet's Send button.
pub const SPENDING_SEND_BUTTON: &str = "Send from the spending wallet";

/// Pending U0: the spending wallet after step (0) of the compromise flow.
pub const SPENDING_RECEIVE_STOPPED: &str =
    "Receiving stopped: this computer was reported lost or compromised.";

// Words of refugium-view `dashboard/format.rs` (Studio P0, B-18).
pub const ESTIMATED_NO_NODE: &str = "estimated, no node";
pub const ORIGIN: &str = "Origin";
pub fn epoch_2(p1: impl std::fmt::Display) -> String {
    format!("Epoch {}", p1)
}
pub const ORIGIN_EPOCH: &str = "Origin epoch";
pub fn epoch_3(n: impl std::fmt::Display) -> String {
    format!("Epoch {n}")
}
pub fn mr_epoch(p1: impl std::fmt::Display, n: impl std::fmt::Display) -> String {
    format!("{} (mr epoch {n})", p1)
}

// Words of refugium-view `dashboard/mod.rs` (Studio P0, B-18).
pub const EMPTY_3: &str = "Empty";
pub const FUNDED: &str = "Funded";
pub const REFRESH_SOON: &str = "Refresh soon";
pub const MOVE_SOON: &str = "Move soon";
pub const OPEN_3: &str = "Open";
pub const CONSENT_NOW_ADVANCED: &str = "Consent now (Advanced)";
pub const USE_THE_LONGEST_LEAD: &str = "Use the longest lead";
pub const ENTER_THE_CONSENT_LINES_AGAIN: &str = "Enter the consent lines again";
pub fn can_spend_in_from_refresh_these(
    p1: impl std::fmt::Display,
    who: impl std::fmt::Display,
    amt: impl std::fmt::Display,
    title: impl std::fmt::Display,
) -> String {
    format!(
        "{who} can spend {amt} in {title} from {}: refresh these coins before then.",
        p1
    )
}
pub fn can_spend_in_from_move_these(
    p1: impl std::fmt::Display,
    who: impl std::fmt::Display,
    amt: impl std::fmt::Display,
    title: impl std::fmt::Display,
) -> String {
    format!(
        "{who} can spend {amt} in {title} from {}: move these coins before then.",
        p1
    )
}
pub fn can_spend_in_now_move_these(
    who: impl std::fmt::Display,
    amt: impl std::fmt::Display,
    title: impl std::fmt::Display,
) -> String {
    format!("{who} can spend {amt} in {title} now: move these coins.")
}
pub fn any_time_2(p1: impl std::fmt::Display) -> String {
    format!("{}: any time", p1)
}
pub fn from_2(p1: impl std::fmt::Display, p2: impl std::fmt::Display) -> String {
    format!("{}: from {}", p1, p2)
}
pub fn after_each_deposit_earliest(
    p1: impl std::fmt::Display,
    p2: impl std::fmt::Display,
    wait: impl std::fmt::Display,
) -> String {
    format!("{}: {wait} after each deposit, earliest {}", p1, p2)
}
pub fn after_each_deposit_5(p1: impl std::fmt::Display, wait: impl std::fmt::Display) -> String {
    format!("{}: {wait} after each deposit", p1)
}
pub const NO_COINS_2: &str = "no coins";
pub const OPENS_2: &str = ", opens ";

// Words of refugium-view `dashboard/texts.rs` (Studio P0, B-18).
pub fn can_spend_in(p1: impl std::fmt::Display, who: impl std::fmt::Display) -> String {
    format!("{who} can spend in {}", p1)
}
pub fn can_spend_now(who: impl std::fmt::Display) -> String {
    format!("{who} can spend now")
}
pub fn and_more(n: impl std::fmt::Display) -> String {
    format!(" (and {n} more)")
}
pub fn left_arrow_title_line(
    title: impl std::fmt::Display,
    warn: impl std::fmt::Display,
    tail: impl std::fmt::Display,
) -> String {
    format!("\u{2190} {title}: {warn}{tail}")
}
pub const W_1_FUNDED_MEMBER: &str = "1 funded member";
pub fn funded_members_2(funded_members: impl std::fmt::Display) -> String {
    format!("{funded_members} funded members")
}
pub fn across_and_the_spending_wallet(
    setups: impl std::fmt::Display,
    s: impl std::fmt::Display,
) -> String {
    format!("Across {setups} {s} and the spending wallet")
}
