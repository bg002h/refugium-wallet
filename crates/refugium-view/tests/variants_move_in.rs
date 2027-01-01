//! S-8 variants move-in, model rows (design/SPEC_variants_move_in.md VM-15 and the plan's `vmp_`
//! rows, design/PLAN_variants_move_in.md). Each test is named exactly as its row. The tip of
//! every fixture is `TIP` (324,700); a spec cell's "tip" is that value.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod balance_support;
mod send_support;
#[allow(dead_code)]
mod support;
mod variants_support;
mod watch_support;

use refugium_view::action::{ActionView, BlockView};
use refugium_view::balance::{BalanceModel, FirstEpoch};
use refugium_view::dashboard::format::{self as fmt, Dating};
use refugium_view::variants::{ButtonInput, VariantNotice, button};
use refugium_view::wallet::days_to_date;
use variants_support::*;
use watch_support::TIP_TIME;

// ---- the spec's texts, as the rows quote them ---------------------------------------------

const REFUGE: &str = "Rainy-day refuge";
const T_AC_22: &str = "I know my heir can spend this immediately";
const T_AC_23: &str = "Type the sentence above. Letter case and extra spaces do not matter.";
const T_AC_24: &str = "The sentence matches.";
const T_AC_25: &str = "Continue turns on when the sentence matches.";
const T_AC_29: &str = "Continue turns on when the box is ticked.";
const T_AC_33: &str =
    "The chain moved since you opened this screen. Check what changes and confirm again.";
const T_VM_40: &str = "To move them anyway, type this sentence:";
const T_VM_55: &str = "I understand this move could give my heirs access sooner.";
const T_VM_18: &str = "Variant 1 holds no confirmed coins to move yet.";
const T_WS_19: &str = "Refugium Wallet cannot tell which epoch of Rainy-day refuge takes deposits: mr refused, as shown below.";

fn tip() -> fmt::Tip {
    fmt::Tip {
        height: TIP as i64,
        time: TIP_TIME as i64,
    }
}
/// `format::block(h)`.
fn blk(h: u64) -> String {
    fmt::block(h as i64)
}
/// `<WHEN h>`.
fn when_h(h: u64) -> String {
    match fmt::about_when(h as i64, Dating::Live(tip())) {
        Some(a) => format!("{}, {a}", blk(h)),
        None => blk(h),
    }
}
/// `<DAYS>`.
fn days(h: u64) -> String {
    days_to_date(h as i64, TIP).expect("days")
}
fn wt(n: u64) -> String {
    fmt::wait_text(u32::try_from(n).unwrap())
}
/// A coin of `c` confirmations opens at `TIP - c + 1 + n` for a wait of `n` blocks.
fn opens(c: u64, n: u64) -> u64 {
    TIP - c + 1 + n
}
/// T-VM-01 for a wait of `n` blocks.
fn vname(s: u64, n: u64) -> String {
    format!(
        "Variant {s}, {}",
        wt(n).replacen(" blocks (", "-block wait (", 1)
    )
}
const PRE: &str = "A variant is a copy of this wallet with a different wait. ";
fn post(e: &str, sum: &str) -> String {
    format!(
        "The dashboard counts them in {e}'s {sum}. A future version shows each variant as its own wallet."
    )
}
/// T-VM-11 (`clause` ", before any coins here" or "").
fn t11(vn: u64, mn: u64, hv: u64, sum: &str, clause: &str) -> String {
    format!(
        "{PRE}This one waits {}, not {}: its coins have {} left and open to your heirs at {}{clause}. {}",
        wt(vn),
        wt(mn),
        wt(hv - TIP),
        when_h(hv),
        post("Epoch I", sum)
    )
}
/// The `hv` of a variant coin of `c` confirmations with a wait of `n`.
fn t14(sum: &str) -> String {
    format!(
        "A variant is a copy of this wallet with other locks, so its coins may open to your heirs at another time than the coins here. {}",
        post("Epoch I", sum)
    )
}
/// A Main wallet label's paths with a wait of `n` blocks and an epoch date at height `h`.
fn dated(n: u64, h: u64) -> String {
    format!(
        "@0 any time; @1 each UTXO's confirmation + {} blocks; @1 from height {}",
        fmt::int(n as i64),
        fmt::int(h as i64)
    )
}
fn wait_only(n: u64) -> String {
    format!(
        "@0 any time; @1 each UTXO's confirmation + {} blocks",
        fmt::int(n as i64)
    )
}
fn notice(f: &Fx, slot: u64) -> VariantNotice {
    f.notices()
        .expect("a read with amounts")
        .notices
        .into_iter()
        .find(|n| n.slot == slot)
        .expect("the variant's notice")
}

/// The board's fixture: wallet (0, 1) wait 52,560 with 0.35 confirmed (10 confirmations),
/// variant (0, 1, 1) wait 26,280 with 0.02 confirmed (2 confirmations).
fn board() -> Spec {
    Spec::kind(1, "deposits", MAIN_52)
        .with_main(&[("0.35000000", 10)])
        .with_variant(1, VAR_26, &[("0.02000000", 2)])
}

// ---- group A: the notice and the header line -----------------------------------------------

/// VM-4 (c), T-VM-07, T-VM-11.
#[test]
fn vm_notice_board_text() {
    let f = fx(board());
    let n = notice(&f, 1);
    assert_eq!(
        n.heading,
        format!(
            "This epoch also holds 0.02000000 sBTC in {}, which this version does not show",
            vname(1, 26_280)
        )
    );
    assert_eq!(
        n.body,
        t11(
            26_280,
            52_560,
            opens(2, 26_280),
            "0.37000000 sBTC",
            ", before any coins here"
        )
    );
    assert_eq!(n.details, None, "no Show details for T-VM-11");
}

/// VM-4 (c), T-VM-13: wallet (0, 1)'s coin opens first.
#[test]
fn vm_notice_main_opens_first() {
    let f = fx(Spec::kind(1, "deposits", MAIN_52)
        .with_main(&[("0.35000000", 52_000)])
        .with_variant(1, VAR_26, &[("0.02000000", 2)]));
    assert_eq!(
        notice(&f, 1).body,
        t11(26_280, 52_560, opens(2, 26_280), "0.37000000 sBTC", "")
    );
}

/// T-VM-12: wallet (0, 1) holds no output.
#[test]
fn vm_notice_main_empty() {
    let f = fx(Spec::kind(1, "deposits", MAIN_52).with_variant(1, VAR_26, &[("0.02000000", 2)]));
    assert_eq!(
        notice(&f, 1).body,
        t11(26_280, 52_560, opens(2, 26_280), "0.02000000 sBTC", "")
    );
}

/// T-VM-02, T-VM-08.
#[test]
fn vm_notice_no_wait() {
    let f = fx(Spec::kind(1, "deposits", MAIN_52)
        .with_main(&[("0.35000000", 10)])
        .with_variant(1, "@0 any time", &[("0.02000000", 2)]));
    let n = notice(&f, 1);
    assert_eq!(
        n.heading,
        "This epoch also holds 0.02000000 sBTC in Variant 1, no wait, which this version does not show"
    );
    assert_eq!(
        n.body,
        format!(
            "{PRE}This one has no wait: your heirs can spend its coins now. {}",
            post("Epoch I", "0.37000000 sBTC")
        )
    );
}

/// T-VM-09.
#[test]
fn vm_notice_wait_ended() {
    let f = fx(Spec::kind(1, "deposits", MAIN_52)
        .with_main(&[("0.35000000", 10)])
        .with_variant(1, VAR_26, &[("0.02000000", 30_000)]));
    assert_eq!(
        notice(&f, 1).body,
        format!(
            "{PRE}This one's wait has ended: your heirs can spend its coins now. {}",
            post("Epoch I", "0.37000000 sBTC")
        )
    );
}

/// `rw-wait-page-hides-open-key`: a second path open now; the notice gives the wait to its path.
#[test]
fn vm_notice_names_the_path_that_waits() {
    let paths =
        |n: &str| format!("@0, @1 any time; @2 any time; @3 each UTXO's confirmation + {n} blocks");
    let body = |conf| {
        let f = fx(Spec::kind(1, "deposits", &paths("52,560"))
            .with_main(&[("0.35000000", 10)])
            .with_variant(1, &paths("26,280"), &[("0.02000000", conf)]));
        let who = if f.m.kept(&f.node).unwrap().roles_known {
            "Heir 2"
        } else {
            "Heir or emergency key 2"
        };
        (notice(&f, 1).body, who)
    };
    let (running, who) = body(2);
    let ordinary = t11(
        26_280,
        52_560,
        opens(2, 26_280),
        "0.37000000 sBTC",
        ", before any coins here",
    );
    assert_eq!(running, ordinary.replace("your heirs", who));
    let (ended, who) = body(30_000);
    assert!(
        ended.contains(&format!("wait has ended: {who} can spend its coins now.")),
        "{ended}"
    );
}

/// VM-4 (b), T-VM-10, T-VM-18: the one unconfirmed output.
#[test]
fn vm_notice_unconfirmed_only() {
    let f = fx(Spec::kind(1, "deposits", MAIN_52)
        .with_main(&[("0.35000000", 10)])
        .with_variant(1, VAR_26, &[("0.02000000", 0)]));
    let n = notice(&f, 1);
    assert_eq!(
        n.body,
        format!(
            "{PRE}Its coins are not confirmed yet. {}",
            post("Epoch I", "0.37000000 sBTC")
        )
    );
    assert_eq!(n.unconfirmed, None, "no T-VM-15: the body already says so");
    assert!(!n.button.enabled);
    assert_eq!(n.button.reason.as_deref(), Some(T_VM_18));
}

/// T-VM-15: the unconfirmed amount; the button stays on.
#[test]
fn vm_notice_unconfirmed_line() {
    let f = fx(Spec::kind(1, "deposits", MAIN_52)
        .with_main(&[("0.35000000", 10)])
        .with_variant(1, VAR_26, &[("0.02000000", 2), ("0.00500000", 0)]));
    let n = notice(&f, 1);
    assert_eq!(
        n.body,
        t11(
            26_280,
            52_560,
            opens(2, 26_280),
            "0.37500000 sBTC",
            ", before any coins here"
        )
    );
    assert_eq!(
        n.unconfirmed.as_deref(),
        Some(
            "0.00500000 sBTC in Variant 1 is not confirmed yet and stays there. Once it confirms, move it too."
        )
    );
    assert!(n.button.enabled, "{:?}", n.button);
    assert_eq!(n.button.label, "Move them into this wallet");
    assert_eq!(n.button.reason, None);
}

/// T-VM-01, T-VM-03, T-VM-14, with Show details holding the variant's label.
#[test]
fn vm_notice_other_variant() {
    // (1) the same 52,560 wait as the Main wallet.
    let f = fx(Spec::kind(1, "deposits", MAIN_52)
        .with_main(&[("0.35000000", 10)])
        .with_variant(1, MAIN_52, &[("0.02000000", 2)]));
    let n = notice(&f, 1);
    assert_eq!(
        n.heading,
        format!(
            "This epoch also holds 0.02000000 sBTC in {}, which this version does not show",
            vname(1, 52_560)
        )
    );
    assert_eq!(n.body, t14("0.37000000 sBTC"));
    assert_eq!(n.details, Some(variant_label(1, 1, MAIN_52)));
    // (2) a from-height lock and no wait.
    let paths = "@0 any time; @1 from height 400,000";
    let f = fx(Spec::kind(1, "deposits", MAIN_52)
        .with_main(&[("0.35000000", 10)])
        .with_variant(1, paths, &[("0.02000000", 2)]));
    let n = notice(&f, 1);
    assert_eq!(
        n.heading,
        "This epoch also holds 0.02000000 sBTC in Variant 1, which this version does not show"
    );
    assert_eq!(n.body, t14("0.37000000 sBTC"));
    assert_eq!(n.details, Some(variant_label(1, 1, paths)));
}

/// VM-4 When: by s, smallest first; T-VM-05.
#[test]
fn vm_notice_order() {
    let f = fx(Spec::kind(1, "deposits", MAIN_52)
        .with_main(&[("0.35000000", 10)])
        .with_variant(3, VAR_26, &[("0.03000000", 2)])
        .with_variant(2, VAR_26, &[])
        .with_variant(1, VAR_26, &[("0.02000000", 2)]));
    let ns = f.notices().unwrap();
    assert_eq!(
        ns.notices.iter().map(|n| n.slot).collect::<Vec<_>>(),
        [1, 3]
    );
    assert_eq!(
        ns.header_line.as_deref(),
        Some("0.40000000 sBTC in Epoch I with variants")
    );
}

/// VM-3, T-VM-04.
#[test]
fn vm_header_line() {
    let f = fx(board());
    assert_eq!(
        f.notices().unwrap().header_line.as_deref(),
        Some("0.37000000 sBTC in Epoch I with a variant")
    );
    let f = fx(Spec::kind(1, "deposits", MAIN_52).with_main(&[("0.35000000", 10)]));
    assert_eq!(f.notices().unwrap().header_line, None);
}

/// VM-4 When: a member with no output shows nothing.
#[test]
fn vm_no_notice_without_coins() {
    let f = fx(Spec::kind(1, "deposits", MAIN_52)
        .with_main(&[("0.35000000", 10)])
        .with_variant(1, VAR_26, &[]));
    let ns = f.notices().unwrap();
    assert!(ns.notices.is_empty());
    assert_eq!(ns.header_line, None);
}

/// VM-4 When (plan row): no read with amounts, no notice; with one, the notice.
#[test]
fn vmp_no_read_no_notice() {
    let f = fx(board());
    let none = BalanceModel::new();
    assert!(
        none.variant_notices(&f.m, &f.node, 0, 1, REFUGE).is_none(),
        "no read, no notice, no header line, no button"
    );
    assert_eq!(f.notices().unwrap().notices.len(), 1);
}

/// VM-9 (F8): the variant keeps its unconfirmed output after the move; the notice stays.
#[test]
fn vm_after_partial_move() {
    let f = fx(Spec::kind(1, "deposits", MAIN_52)
        .with_main(&[("0.01990000", 0)])
        .with_variant(1, VAR_26, &[("0.00500000", 0)]));
    let ns = f.notices().unwrap();
    assert_eq!(ns.notices.len(), 1);
    assert_eq!(
        ns.notices[0].body,
        format!(
            "{PRE}Its coins are not confirmed yet. {}",
            post("Epoch I", "0.02490000 sBTC")
        )
    );
    assert_eq!(
        ns.header_line.as_deref(),
        Some("0.02490000 sBTC in Epoch I with a variant")
    );
}

/// VM-9: after the move is read, no notice, no header line, no stack marks.
#[test]
fn vm_after_move_read() {
    let f = fx(Spec::kind(1, "deposits", MAIN_52)
        .with_main(&[("0.01990000", 0)])
        .with_variant(1, VAR_26, &[]));
    let ns = f.notices().unwrap();
    assert!(ns.notices.is_empty());
    assert_eq!(ns.header_line, None);
    let g = f.b.grid_read(&f.m, &f.node).unwrap();
    let grid = refugium_view::dashboard::grid::Grid::build(&g);
    let cell = grid.cell(0, 1).unwrap();
    assert_eq!((cell.variant_count, cell.variant_amount), (0, 0));
}

// ---- group B: the button and its off reasons ----------------------------------------------

fn input<'a>(
    d: &'a FirstEpoch,
    o: &'a FirstEpoch,
    label: &'a str,
    descriptor: &'a str,
) -> ButtonInput<'a> {
    ButtonInput {
        target_descriptor: "",
        target_label: "",
        refuge: REFUGE,
        e: 1,
        slot: 1,
        job_line: None,
        d,
        o,
        confirmed_coins: true,
        descriptor,
        label,
        target_listed: true,
    }
}

/// VM-5 orders 2 and 7 (plan row).
#[test]
fn vmp_button_off_d_refused_no_target() {
    let any = variant_label(1, 1, VAR_26);
    let refused = FirstEpoch::Refused("mr: no".to_owned());
    let ok = FirstEpoch::Epoch(1);
    // (1) d(k) refused: T-WS-19 and mr's panel.
    let b = button(&input(&refused, &ok, &any, "wsh(a)#aaaaaaaa"));
    assert!(!b.enabled);
    assert_eq!(b.reason.as_deref(), Some(T_WS_19));
    assert!(b.panel, "mr's panel shows");
    // (2) wallet (k, e)'s receive descriptor absent: T-RH-06.
    let mut i = input(&ok, &ok, &any, "wsh(a)#aaaaaaaa");
    i.target_listed = false;
    let b = button(&i);
    assert!(!b.enabled);
    assert_eq!(
        b.reason,
        Some(refugium_view::balance::no_member_for(
            "Rainy-day refuge, Epoch I"
        ))
    );
    assert!(!b.panel);
    // (3) both: the order-2 reason.
    let mut i = input(&refused, &ok, &any, "wsh(a)#aaaaaaaa");
    i.target_listed = false;
    assert_eq!(button(&i).reason.as_deref(), Some(T_WS_19));
}

/// VM-5: the Main wallet's own conditions do not enter the button (plan row).
#[test]
fn vmp_button_main_conditions_ignored() {
    // Wallet (0, 1) has no coins and no any-time part; the variant is otherwise on.
    let f = fx(
        Spec::kind(1, "deposits", "@1 each UTXO's confirmation + 52,560 blocks").with_variant(
            1,
            VAR_26,
            &[("0.02000000", 2)],
        ),
    );
    let n = notice(&f, 1);
    assert!(n.button.enabled, "{:?}", n.button);
}

/// VM-5 order 3.
#[test]
fn vm_button_off_o_refused() {
    let f = fx({
        let mut s = board();
        s.d = FirstEpoch::Epoch(2);
        s.o = FirstEpoch::Refused("mr: no".to_owned());
        s
    });
    let b = notice(&f, 1).button;
    assert!(!b.enabled);
    assert!(b.panel, "mr's panel's text");
    assert_eq!(b.reason, None);
    // The kind of epoch e cannot be told, so no block is drawn (step 1's own view is checked at
    // the end of `vm_step1_lead_cases`, group C).
    let (d, o) = (
        FirstEpoch::Epoch(2),
        FirstEpoch::Refused("mr: no".to_owned()),
    );
    assert_eq!(refugium_view::variants::move_in_kind(1, &d, &o), None);
}

/// VM-5 orders 5 and 6.
#[test]
fn vm_button_off_no_anytime() {
    let d = FirstEpoch::Epoch(1);
    let any = variant_label(1, 1, VAR_26);
    let b = button(&input(&d, &d, &any, "tr(abc)#aaaaaaaa"));
    assert!(b.enabled);
    assert_eq!(b.reason, None);
    let none = variant_label(1, 1, "@1 each UTXO's confirmation + 26,280 blocks");
    let b = button(&input(&d, &d, &none, "wsh(a)#aaaaaaaa"));
    assert!(!b.enabled);
    assert_eq!(
        b.reason.as_deref(),
        Some(refugium_view::send::NO_ANYTIME_TEXT)
    );
}

/// VM-5 order 1 wins over the later reasons.
#[test]
fn vm_button_order() {
    let d = FirstEpoch::Epoch(1);
    let any = variant_label(1, 1, VAR_26);
    let mut i = input(&d, &d, &any, "tr(abc)#aaaaaaaa");
    i.job_line = Some("Refugium Wallet is reading this Refugium's amounts from Bitcoin Core.");
    let b = button(&i);
    assert!(!b.enabled);
    assert_eq!(
        b.reason.as_deref(),
        Some("Refugium Wallet is reading this Refugium's amounts from Bitcoin Core.")
    );
}

// ---- helpers of groups C to F --------------------------------------------------------------

fn open_fx(s: Spec, slot: u64, rate: &str) -> Fx {
    let mut f = fx(s);
    f.open(slot);
    assert!(!f.a.edit_fee(rate), "the rate is accepted");
    f
}
fn blockv(v: &ActionView) -> &BlockView {
    v.block.as_ref().expect("an acknowledgement block")
}
fn sent(f: &Fx) -> Vec<Sent> {
    f.api.sent()
}

fn lead_head(vconf: &str, vn: &str) -> String {
    format!("The {vconf} in {vn} moves into this Main wallet.")
}
fn lead_a(vconf: &str, vn: &str, mn: u64, e: &str) -> String {
    format!(
        "{} After it, those coins wait this wallet's {}, or until {e}'s date if that comes first",
        lead_head(vconf, vn),
        wt(mn)
    )
}
fn lead_b(vconf: &str, vn: &str, mn: u64) -> String {
    format!(
        "{} After it, those coins wait this wallet's {}",
        lead_head(vconf, vn),
        wt(mn)
    )
}
fn lead_c(vconf: &str, vn: &str) -> String {
    format!(
        "{} After it, those coins open to your heirs with this wallet's coins",
        lead_head(vconf, vn)
    )
}
const END_D: &str = ": they open to your heirs later than they do now.";
const END_E: &str = ": they open to your heirs sooner than they do now.";
fn t19f(vconf: &str, vn: &str, e: &str) -> String {
    format!(
        "{} {e} has opened to your heirs, so they can spend these coins as soon as the move confirms.",
        lead_head(vconf, vn)
    )
}
/// The built after_line of a wallet read with no date (`h` the coin's open height).
fn after_line(h: u64) -> String {
    let mut s = format!("Opens to your heirs at {}", blk(h));
    if let Some(a) = fmt::about_when(h as i64, Dating::Live(tip())) {
        s.push_str(&format!(", {a}"));
    }
    s.push_str(&format!(": in {}", wt(h - TIP)));
    s
}
/// The estimated fee text ("0.0000xxxx sBTC") of step 1's Details.
fn fee_of(v: &ActionView) -> String {
    v.details
        .iter()
        .find(|r| r.label == "Network fee, paid from these coins")
        .and_then(|r| r.value.strip_prefix("about "))
        .expect("a fee estimate")
        .to_owned()
}
const NOTHING_CHANGES: &str = "Nothing changes until the transaction is signed and sent.";

// ---- group C: step 1 ------------------------------------------------------------------------

/// VM-6 item 3: Before from V's own reading (`src_kind` None), Into and After.
#[test]
fn vm_step1_picture() {
    let mut f = fx(board());
    f.open(1);
    let v = f.view();
    assert_eq!(v.title, "Move them into this wallet");
    let p = v.picture.expect("the picture");
    let hv = opens(2, 26_280);
    assert_eq!(p.before_head, "Before, in Variant 1");
    assert_eq!(p.before_caption, format!("Opens in {}", wt(hv - TIP)));
    assert_eq!(p.into_head, "Into");
    assert_eq!(p.into_refuge, "Main wallet");
    assert_eq!(p.into_epoch, "Epoch I");
    assert_eq!(p.into_amount, "0.35000000 + 0.02000000 sBTC");
    assert_eq!(p.after_head, "After, in the Main wallet");
    assert_eq!(p.after_caption, after_line(TIP + 1 + 52_560));
    assert!(p.time_line.is_none(), "no time line");
    // Epoch e open: a variant in an open epoch can still be closed.
    let mut f = fx(Spec::kind(0, "open", &wait_only(52_560))
        .with_main(&[("0.35000000", 10)])
        .with_variant(1, VAR_26, &[("0.02000000", 2)]));
    f.open(1);
    let p = f.view().picture.expect("the picture");
    assert_eq!(p.before_caption, format!("Opens in {}", wt(hv - TIP)));
    assert_ne!(p.before_caption, "Open to your heirs now");
}

/// VM-6 item 5: the Details rows in order.
#[test]
fn vm_step1_details() {
    let f = open_fx(board().with_real(), 1, "1.5");
    let v = f.view();
    let fee = fee_of(&v);
    let h = TIP + 1 + 52_560;
    let new_wait = match fmt::about_when(h as i64, Dating::Live(tip())) {
        Some(a) => format!("{} · {a}", blk(h)),
        None => blk(h),
    };
    let rows: Vec<(String, String)> = v
        .details
        .iter()
        .map(|r| (r.label.clone(), r.value.clone()))
        .collect();
    assert_eq!(
        rows,
        vec![
            (
                format!("Coins moved, from {}", vname(1, 26_280)),
                "0.02000000 sBTC".to_owned()
            ),
            (
                "Network fee, paid from these coins".to_owned(),
                format!("about {fee}")
            ),
            (
                "Arrives in the Main wallet".to_owned(),
                format!("0.02000000 sBTC minus about {fee}")
            ),
            ("Their new wait ends".to_owned(), new_wait),
            (
                "After this, the Epoch I cell".to_owned(),
                format!(
                    "follows the Main wallet: {} left, no stack marks",
                    wt(opens(10, 52_560) - TIP)
                )
            ),
        ]
    );
}

/// VM-6 item 5: a second variant with coins takes the cell row away.
#[test]
fn vm_step1_details_no_cell_row() {
    let f = open_fx(
        board().with_variant(2, VAR_26, &[("0.01000000", 2)]),
        1,
        "1.5",
    );
    let v = f.view();
    assert!(
        v.details.iter().all(|r| !r.label.starts_with("After this")),
        "{:?}",
        v.details
    );
    assert_eq!(v.details.len(), 4);
}

/// T-VM-19a to T-VM-19h.
#[test]
fn vm_step1_lead_cases() {
    let v2 = "0.02000000 sBTC";
    let name = vname(1, 26_280);
    let lead = |s: Spec| {
        let mut f = fx(s);
        f.open(1);
        f.view().lead
    };
    // (1) a wait wallet with an epoch date, the variant's wait shorter: later.
    let s = Spec::kind(1, "deposits", &dated(52_560, TIP + 60_000))
        .with_main(&[("0.35000000", 10)])
        .with_variant(1, VAR_26, &[("0.02000000", 2)]);
    assert_eq!(
        lead(s),
        format!("{}{END_D}", lead_a(v2, &name, 52_560, "Epoch I"))
    );
    // (2) no date.
    assert_eq!(
        lead(board()),
        format!("{}{END_D}", lead_b(v2, &name, 52_560))
    );
    // (3) a date wallet whose date is a height, a no-wait variant.
    let s = Spec::kind(
        1,
        "deposits",
        &format!("@0 any time; @1 from height {}", TIP + 40_000),
    )
    .with_main(&[("0.35000000", 10)])
    .with_variant(1, "@0 any time", &[("0.02000000", 2)]);
    assert_eq!(
        lead(s),
        format!("{}{END_D}", lead_c(v2, "Variant 1, no wait"))
    );
    // (4) a wait of 105,120, one confirmation: sooner for every coin.
    let s = Spec::kind(1, "deposits", &dated(52_560, TIP + 300_000))
        .with_main(&[("0.35000000", 10)])
        .with_variant(1, &wait_only(105_120), &[("0.02000000", 1)]);
    assert_eq!(
        lead(s),
        format!(
            "{}{END_E}",
            lead_a(v2, &vname(1, 105_120), 52_560, "Epoch I")
        )
    );
    // (5) the A/B fixture: some sooner.
    let h = TIP + 26_000;
    let s = Spec::kind(1, "deposits", &dated(52_560, h)).with_variant(
        1,
        VAR_26,
        &[("0.01000000", 20_000), ("0.01000000", 1)],
    );
    assert_eq!(
        lead(s),
        format!(
            "{}: some of them open to your heirs sooner than they do now, at {}.",
            lead_a(v2, &name, 52_560, "Epoch I"),
            when_h(h)
        )
    );
    // (6) epoch e open: T-VM-19f alone.
    let s = Spec::kind(0, "open", &dated(52_560, 300_000)).with_variant(
        1,
        VAR_26,
        &[("0.02000000", 2)],
    );
    assert_eq!(lead(s), t19f(v2, &name, "Origin"));
    // (7) epoch e inside the lead.
    let h = TIP + 30_000;
    let s = Spec::kind(1, "lead", &dated(52_560, h)).with_variant(1, VAR_26, &[("0.02000000", 2)]);
    assert_eq!(
        lead(s),
        format!(
            "{}: they open to your heirs at {}, {} from now.",
            lead_a(v2, &name, 52_560, "Epoch I"),
            blk(h),
            days(h)
        )
    ); // (8) o(k) refused while e < d(k) (VM-5 order 3): the kind cannot be told, no block is drawn.
    let mut s = board();
    s.d = FirstEpoch::Epoch(2);
    s.o = FirstEpoch::Refused("mr: no".to_owned());
    let mut f = fx(s);
    f.open(1);
    assert!(f.view().block.is_none(), "no block drawn");
}

/// VM-6 item 7 and item 2: the box lines in order, the fold closed.
#[test]
fn vm_box_lines() {
    let f = open_fx(board(), 1, "1.5");
    let v = f.view();
    assert_eq!(v.box_heading, "Signing and sending");
    assert_eq!(
        v.box_lines,
        vec![
            "When you continue, Refugium saves this transaction as an unsigned PSBT file. This computer's wallet needs Variant 1's descriptor to spend these coins: Refugium added it from your seed phrases and Refugium plate when it set up this wallet. Sign the PSBT on your signer and send it with your own tools: Refugium Wallet cannot sign or broadcast in this version.".to_owned(),
            "Your signer needs Variant 1's policy registered before it signs this.".to_owned(),
            "It can be signed only by a path that spends at any time: Owner.".to_owned(),
            "Nothing moves until the signed transaction is sent and confirms.".to_owned(),
            NOTHING_CHANGES.to_owned(),
        ]
    );
    assert!(!v.fold.expect("the fold").open, "closed on every open");
}

/// VM-6 item 7: the fold sits directly under T-VM-21; opened it shows the descriptor and label.
#[test]
fn vm_policy_fold_shown() {
    let mut f = open_fx(board(), 1, "1.5");
    let v = f.view();
    let fold = v.fold.expect("the fold");
    assert_eq!(fold.after, 2, "directly under the second box line");
    assert!(!fold.open);
    f.a.set_fold(true);
    let fold = f.view().fold.unwrap();
    assert!(fold.open);
    assert_eq!(
        fold.rows,
        vec![
            (
                "Receive descriptor of Variant 1".to_owned(),
                "wsh(k0e1v1)#aaaaaaaa".to_owned()
            ),
            ("Label of Variant 1".to_owned(), variant_label(1, 1, VAR_26)),
        ]
    );
    assert!(fold.rows[0].1.contains('#'), "with its checksum");
    // Closed again on every open of step 1.
    f.open(1);
    assert!(!f.view().fold.unwrap().open);
}

/// VM-6 item 7: the fold's descriptor and label equal the kept export's.
#[test]
fn vm_policy_fold_equals_export() {
    let f = open_fx(board(), 1, "1.5");
    let kept = f.m.kept(&f.node).expect("the kept export");
    let w = kept
        .descriptors
        .iter()
        .find(|w| {
            !w.change
                && w.label.starts_with("member (1, 1) ")
                && w.label
                    .rsplit("; ")
                    .next()
                    .is_some_and(|p| p.starts_with("shape 0 (id"))
        })
        .expect("the variant's receive descriptor");
    let mut f = f;
    f.a.set_fold(true);
    let rows = f.view().fold.unwrap().rows;
    assert_eq!(rows[0].1, w.descriptor);
    assert_eq!(rows[1].1, w.label);
}

/// F7: the estimate at or above the amount.
#[test]
fn vm_fee_estimate_blocks_continue() {
    let f = open_fx(
        Spec::kind(1, "deposits", MAIN_52)
            .with_main(&[("0.35000000", 10)])
            .with_variant(1, VAR_26, &[("0.00002000", 2)])
            .with_real(),
        1,
        "100",
    );
    let v = f.view();
    let fee = fee_of(&v);
    assert_eq!(
        v.fee_note.as_deref(),
        Some(
            format!(
                "The network fee at this rate, about {fee}, is as much as these coins hold. Lower the fee rate, or leave them where they are."
            )
            .as_str()
        )
    );
    assert!(!v.cont.enabled);
    assert_eq!(
        v.cont.reason.as_deref(),
        Some("Continue turns on when the fee is below the amount.")
    );
}

/// VM-6 item 1 (plan row): the unconfirmed line on step 1.
#[test]
fn vmp_step1_unconfirmed_line() {
    let mut f = fx(Spec::kind(1, "deposits", MAIN_52)
        .with_main(&[("0.35000000", 10)])
        .with_variant(1, VAR_26, &[("0.02000000", 2), ("0.00500000", 0)]));
    f.open(1);
    assert_eq!(
        f.view().unconfirmed.as_deref(),
        Some(
            "0.00500000 sBTC in Variant 1 is not confirmed yet and stays there. Once it confirms, move it too."
        )
    );
    let mut f = fx(board());
    f.open(1);
    assert_eq!(f.view().unconfirmed, None);
}

/// VM-6 item 3 (plan row).
#[test]
fn vmp_step1_picture_cases() {
    // (1) a no-wait variant: the amber calendar page of e with "Open to your heirs now".
    let mut f = fx(Spec::kind(1, "deposits", MAIN_52)
        .with_main(&[("0.35000000", 10)])
        .with_variant(1, "@0 any time", &[("0.02000000", 2)]));
    f.open(1);
    let p = f.view().picture.unwrap();
    assert!(!p.before.ring && p.before.amber, "the calendar page, amber");
    assert_eq!(p.before_caption, "Open to your heirs now");
    // (2) date locks only and no wait: the built Move's date Before on V's reading.
    let paths = format!("@0 any time; @1 from height {}", TIP + 5_000);
    let mut f = fx(Spec::kind(1, "deposits", MAIN_52)
        .with_main(&[("0.35000000", 10)])
        .with_variant(1, &paths, &[("0.02000000", 2)]));
    f.open(1);
    let p = f.view().picture.unwrap();
    assert!(!p.before.ring);
    assert_eq!(
        p.before_caption,
        format!("Opens to your heirs at {}", blk(TIP + 5_000))
    );
    assert!(p.time_line.is_none());
    // (3) a date wallet (k, e): After is the built Move's date After.
    let main = format!("@0 any time; @1 from height {}", TIP + 40_000);
    let mut f = fx(Spec::kind(1, "deposits", &main).with_variant(1, VAR_26, &[("0.02000000", 2)]));
    f.open(1);
    let p = f.view().picture.unwrap();
    let mut want = format!("Opens to your heirs at {}", blk(TIP + 40_000));
    if let Some(a) = fmt::about_when((TIP + 40_000) as i64, Dating::Live(tip())) {
        want.push_str(&format!(", {a}"));
    }
    assert_eq!(p.after_caption, want);
    assert!(p.time_line.is_none());
}

#[test]
fn move_in_previews_the_variants_calendar_lock() {
    for (paths, caption) in [
        (
            "@0 any time; @1 from 2030-12-15",
            "Calendar date · 2030-12-15".to_owned(),
        ),
        (
            "@0 any time; @1 from height 1,260,000; @1 from 2030-12-15",
            format!(
                "Opens to your heirs at {}\nCalendar date · 2030-12-15",
                blk(1_260_000)
            ),
        ),
    ] {
        let mut f =
            fx(Spec::kind(1, "deposits", MAIN_52).with_variant(1, paths, &[("0.02000000", 2)]));
        f.open(1);
        assert_eq!(f.view().picture.unwrap().before_caption, caption);
    }
}

/// VM-6 item 5 (plan row): the conditions of the rows.
#[test]
fn vmp_step1_details_conditions() {
    let has = |v: &ActionView, l: &str| v.details.iter().any(|r| r.label == l);
    // (1) a date wallet with an epoch date: "Opens to your heirs", no T-VM-29.
    let main = format!("@0 any time; @1 from height {}", TIP + 40_000);
    let f = open_fx(
        Spec::kind(1, "deposits", &main).with_variant(1, VAR_26, &[("0.02000000", 2)]),
        1,
        "1.5",
    );
    let v = f.view();
    assert!(has(&v, "Opens to your heirs"), "{:?}", v.details);
    assert!(!has(&v, "Their new wait ends"));
    // (2) an unconfirmed output: no T-VM-30 row.
    let f = open_fx(
        Spec::kind(1, "deposits", MAIN_52)
            .with_main(&[("0.35000000", 10)])
            .with_variant(1, VAR_26, &[("0.02000000", 2), ("0.00100000", 0)]),
        1,
        "1.5",
    );
    assert!(!has(&f.view(), "After this, the Epoch I cell"));
    // (3) f at or below the tip: Main's coin long open.
    let f = open_fx(
        Spec::kind(1, "deposits", MAIN_52)
            .with_main(&[("0.35000000", 60_000)])
            .with_variant(1, VAR_26, &[("0.02000000", 2)]),
        1,
        "1.5",
    );
    assert!(!has(&f.view(), "After this, the Epoch I cell"));
    // (4) a calendar date (K2): no T-VM-30 row.
    let main = format!("{}; @1 from 2030-03-01", wait_only(52_560));
    let f = open_fx(
        Spec::kind(1, "deposits", &main)
            .with_main(&[("0.35000000", 10)])
            .with_variant(1, VAR_26, &[("0.02000000", 2)]),
        1,
        "1.5",
    );
    assert!(!has(&f.view(), "After this, the Epoch I cell"));
    // (5) no fee estimate yet.
    let mut f = fx(board());
    f.open(1);
    let v = f.view();
    assert_eq!(
        v.details[1],
        refugium_view::action::picture::DetailRow {
            label: "Network fee, paid from these coins".to_owned(),
            value: "Shown at the next step".to_owned()
        }
    );
}

// ---- group E: the acknowledgement blocks ---------------------------------------------------

fn gate(f: &Fx) -> (bool, Option<String>) {
    let v = f.view();
    (v.cont.enabled, v.cont.reason)
}
const VAR_SECONDS: &str = "@0 any time; @1 each UTXO's confirmation + 172,800 seconds";
fn t48(e: &str, after: &str) -> String {
    format!(
        "Moved into {e}, these coins open to your heirs {after}, which may be sooner than they do now"
    )
}
fn t49a(after: &str) -> String {
    format!(
        "Refugium cannot tell when the coins in Variant 1 open to your heirs, so it cannot tell whether this move opens them sooner. Moved into this wallet, these coins open to your heirs {after}."
    )
}
fn tick_k1(h: u64) -> String {
    format!(
        "I know my heir can spend this from {}, {} from now.",
        blk(h),
        days(h)
    )
}
fn after_k1(h: u64) -> String {
    format!("at {}, {} from now", blk(h), days(h))
}
fn field_ok(v: &ActionView) {
    let s = blockv(v).sentence.as_ref().expect("the sentence field");
    assert_eq!(
        (s.label, s.sentence, s.text.as_str()),
        (
            T_VM_40,
            if blockv(v).tick.is_some() {
                refugium_view::variants::TIMING_SENTENCE
            } else {
                T_AC_22
            },
            ""
        )
    );
    assert_eq!(s.hint, T_AC_23);
}

/// Walk the "both" gate: the sentence is read first, then the box.
fn both_gate(f: &mut Fx) {
    assert_eq!(gate(f), (false, Some(T_AC_25.to_owned())));
    f.a.edit_sentence(refugium_view::variants::TIMING_SENTENCE);
    assert_eq!(f.view().block.unwrap().sentence.unwrap().hint, T_AC_24);
    assert_eq!(gate(f), (false, Some(T_AC_29.to_owned())));
    f.a.edit_sentence("");
    f.a.set_tick(true);
    assert_eq!(
        gate(f),
        (false, Some(T_AC_25.to_owned())),
        "ticked, field empty"
    );
    f.a.edit_sentence(refugium_view::variants::TIMING_SENTENCE);
    assert_eq!(gate(f), (true, None));
}

/// VM-6 item 8 (open), VM-7 step 4, F5.
#[test]
fn vm_open_epoch_typed_confirm() {
    let mut f = open_fx(
        Spec::kind(0, "open", &dated(52_560, 300_000))
            .with_main(&[("0.35000000", 10)])
            .with_variant(1, VAR_26, &[("0.02000000", 2)]),
        1,
        "1.5",
    );
    assert!(notice(&f, 1).button.enabled);
    let v = f.view();
    let hv = opens(2, 26_280);
    assert_eq!(v.lead, t19f("0.02000000 sBTC", &vname(1, 26_280), "Origin"));
    let b = blockv(&v);
    assert_eq!(
        b.heading.as_deref(),
        Some(
            "Origin has opened to your heirs: they can spend these coins as soon as this move confirms"
        )
    );
    assert_eq!(
        b.lines,
        vec![format!(
            "Origin opened to your heirs at {}. Moved into this wallet, these coins are under that date: your heirs can spend them as soon as the move confirms, while in Variant 1 they open at {}.",
            blk(300_000),
            when_h(hv)
        )]
    );
    assert!(b.tick.is_none());
    field_ok(&v);
    assert_eq!(gate(&f), (false, Some(T_AC_25.to_owned())));
    f.a.edit_sentence("  i KNOW my heir  can spend this immediately ");
    assert_eq!(gate(&f), (true, None));
    assert_eq!(f.view().block.unwrap().sentence.unwrap().hint, T_AC_24);
    f.build_ok();
    assert!(f.a.at_step2());
    assert!(sent(&f)[0].5, "accept_deadline");
}

#[test]
fn uc_regression_move_in_acknowledges_only_an_open_heir_path() {
    let alternatives = dated(52_560, 300_000);
    let together =
        "@0 any time; @1 from height 300,000 and each UTXO's confirmation + 52,560 blocks";
    for (paths, expected_height) in [
        (alternatives.as_str(), 300_000),
        (together, TIP + 1 + 52_560),
    ] {
        let spec = Spec::kind(0, "open", paths).with_variant(1, VAR_26, &[("0.02000000", 2)]);
        let f = open_fx(spec, 1, "1.5");
        assert!(notice(&f, 1).button.enabled);
        let wallet = refugium_view::wallet::read_label(&main_descs(0, paths)[0].label).unwrap();
        assert_eq!(wallet.coin_open_height(TIP + 1), Some(expected_height));
        let view = f.view();
        let sentence = view
            .block
            .as_ref()
            .and_then(|block| block.sentence.as_ref());
        let requires_immediate =
            sentence.is_some_and(|s| s.sentence == "I know my heir can spend this immediately");
        assert_eq!(requires_immediate, expected_height <= TIP + 1);
    }
}

/// VM-6 item 8 (inside the lead): the tick names `h`, the moved coins' opening.
#[test]
fn vm_inside_lead_tick_names_after_height() {
    for (main, h) in [
        (dated(52_560, TIP + 20_000), TIP + 20_000),
        (dated(4_320, TIP + 20_000), TIP + 1 + 4_320),
    ] {
        let mut f = open_fx(
            Spec::kind(1, "lead", &main)
                .with_main(&[("0.35000000", 10)])
                .with_variant(1, VAR_26, &[("0.02000000", 2)]),
            1,
            "1.5",
        );
        let v = f.view();
        let b = blockv(&v);
        assert!(b.sentence.is_none(), "no field inside the lead");
        let t = b.tick.as_ref().expect("the tick box");
        assert_eq!(t.label, tick_k1(h));
        assert!(!t.ticked);
        assert_eq!(gate(&f), (false, Some(T_AC_29.to_owned())));
        f.a.set_tick(true);
        assert_eq!(gate(&f), (true, None));
        f.build_ok();
        assert!(sent(&f)[0].5, "accept_deadline");
    }
}

/// VM-2 kinds when d(k) is none: e = 0 open, e = 1 inside the lead; the button is on.
#[test]
fn vm_dk_none_kinds() {
    for (e, sentence) in [(0, true), (1, false)] {
        let mut s = Spec::kind(
            e,
            "open",
            &dated(52_560, if e == 0 { 300_000 } else { TIP + 10_000 }),
        )
        .with_variant(1, VAR_26, &[("0.02000000", 2)]);
        s.d = FirstEpoch::None;
        s.o = FirstEpoch::Epoch(1);
        let mut f = fx(s);
        f.open(1);
        assert!(notice(&f, 1).button.enabled);
        let v = f.view();
        let b = blockv(&v);
        assert_eq!(
            (b.sentence.is_some(), b.tick.is_some()),
            (sentence, !sentence)
        );
    }
}

/// VM-6 item 8: the move opens later (T-VM-19d): no block.
#[test]
fn vm_deposits_no_block() {
    let mut f = open_fx(board(), 1, "1.5");
    let v = f.view();
    assert!(v.block.is_none());
    assert!(v.cont.enabled);
    f.build_ok();
    assert!(!sent(&f)[0].5, "accept_deadline");
}

fn sooner_heading(h: u64) -> String {
    format!(
        "These coins open to your heirs sooner once moved into Epoch I: from {}, {} from now",
        blk(h),
        days(h)
    )
}

/// T-VM-19e, T-VM-44, T-VM-45: every coin sooner; both the sentence and the box.
#[test]
fn vm_sooner_all_tick_names_after_height() {
    let h = TIP + 1 + 52_560;
    let hv = opens(1, 105_120);
    let mut f = open_fx(
        Spec::kind(1, "deposits", &dated(52_560, TIP + 300_000))
            .with_main(&[("0.35000000", 10)])
            .with_variant(1, &wait_only(105_120), &[("0.02000000", 1)]),
        1,
        "1.5",
    );
    let v = f.view();
    assert!(v.lead.ends_with(END_E), "{}", v.lead);
    let b = blockv(&v);
    assert_eq!(b.heading.as_deref(), Some(sooner_heading(h).as_str()));
    assert_eq!(
        b.lines,
        vec![format!(
            "In Variant 1 these coins open to your heirs at {}. Moved into this wallet, they all open to your heirs at {}, so some or all of them open sooner than they do now.",
            when_h(hv),
            when_h(h)
        )]
    );
    assert_eq!(b.tick.as_ref().unwrap().label, tick_k1(h));
    field_ok(&v);
    both_gate(&mut f);
    f.build_ok();
    assert!(!sent(&f)[0].5, "accept_deadline");
}

/// T-VM-19h, T-VM-45 (oldest and newest).
#[test]
fn vm_sooner_some_tick_names_after_height() {
    let h = TIP + 26_000;
    let (hv, hy) = (opens(20_000, 26_280), opens(1, 26_280));
    let mut f = open_fx(
        Spec::kind(1, "deposits", &dated(52_560, h)).with_variant(
            1,
            VAR_26,
            &[("0.01000000", 20_000), ("0.01000000", 1)],
        ),
        1,
        "1.5",
    );
    let v = f.view();
    assert!(
        v.lead.ends_with(&format!(
            ": some of them open to your heirs sooner than they do now, at {}.",
            when_h(h)
        )),
        "{}",
        v.lead
    );
    let b = blockv(&v);
    assert_eq!(b.heading.as_deref(), Some(sooner_heading(h).as_str()));
    assert_eq!(
        b.lines,
        vec![format!(
            "In Variant 1 your oldest coin opens to your heirs at {} and your newest at {}. Moved into this wallet, they all open to your heirs at {}, so some or all of them open sooner than they do now.",
            when_h(hv),
            when_h(hy),
            when_h(h)
        )]
    );
    assert_eq!(b.tick.as_ref().unwrap().label, tick_k1(h));
    field_ok(&v);
    both_gate(&mut f);
}

/// VM-6 item 8 (unknown source: the variant label is not readable), T-VM-48, T-VM-49a.
#[test]
fn vm_unknown_label_confirm() {
    for (date, h) in [
        (TIP + 30_000, TIP + 30_000),
        (TIP + 300_000, TIP + 1 + 52_560),
    ] {
        let mut f = open_fx(
            Spec::kind(1, "deposits", &dated(52_560, date))
                .with_main(&[("0.35000000", 10)])
                .with_variant(1, VAR_SECONDS, &[("0.02000000", 2)]),
            1,
            "1.5",
        );
        assert!(notice(&f, 1).button.enabled, "no VM-5 reason");
        let v = f.view();
        assert_eq!(
            v.lead,
            format!(
                "{}.",
                lead_a("0.02000000 sBTC", "Variant 1", 52_560, "Epoch I")
            )
        );
        let b = blockv(&v);
        assert_eq!(
            b.heading.as_deref(),
            Some(t48("Epoch I", &after_k1(h)).as_str())
        );
        assert_eq!(b.lines, vec![t49a(&after_k1(h))]);
        assert_eq!(b.tick.as_ref().unwrap().label, tick_k1(h));
        field_ok(&v);
        both_gate(&mut f);
        f.build_ok();
        assert!(!sent(&f)[0].5, "accept_deadline");
    }
}

/// The same with no epoch date: the block names `h`, the end of the new wait.
#[test]
fn vm_unknown_label_no_epoch_date_confirm() {
    let h = TIP + 1 + 52_560;
    let mut f = open_fx(
        Spec::kind(1, "deposits", MAIN_52)
            .with_main(&[("0.35000000", 10)])
            .with_variant(1, VAR_SECONDS, &[("0.02000000", 2)]),
        1,
        "1.5",
    );
    assert!(notice(&f, 1).button.enabled);
    let v = f.view();
    assert_eq!(
        v.lead,
        format!("{}.", lead_b("0.02000000 sBTC", "Variant 1", 52_560))
    );
    let b = blockv(&v);
    assert_eq!(
        b.heading.as_deref(),
        Some(t48("Epoch I", &after_k1(h)).as_str())
    );
    assert_eq!(b.lines, vec![t49a(&after_k1(h))]);
    assert_eq!(b.tick.as_ref().unwrap().label, tick_k1(h));
    field_ok(&v);
    both_gate(&mut f);
    f.build_ok();
    assert!(!sent(&f)[0].5);
}

/// T-VM-48, T-VM-49b, T-VM-43 (K3): a date wallet whose date is not a height.
#[test]
fn vm_unknown_date_confirm() {
    let hv = opens(2, 26_280);
    let mut f = open_fx(
        Spec::kind(1, "deposits", "@0 any time; @1 from 2040-01-01").with_variant(
            1,
            VAR_26,
            &[("0.02000000", 2)],
        ),
        1,
        "1.5",
    );
    assert!(notice(&f, 1).button.enabled);
    let v = f.view();
    assert_eq!(
        v.lead,
        format!("{}.", lead_c("0.02000000 sBTC", &vname(1, 26_280)))
    );
    let b = blockv(&v);
    assert_eq!(
        b.heading.as_deref(),
        Some(t48("Epoch I", "on 2040-01-01").as_str())
    );
    assert_eq!(
        b.lines,
        vec![format!(
            "Refugium cannot turn Epoch I's date into a block height, so it cannot tell whether this move opens these coins sooner. In Variant 1 these coins open to your heirs at {}. Moved into this wallet, these coins open to your heirs on 2040-01-01.",
            when_h(hv)
        )]
    );
    assert_eq!(
        b.tick.as_ref().unwrap().label,
        "I know my heir can spend this from 2040-01-01."
    );
    field_ok(&v);
    both_gate(&mut f);
    f.build_ok();
    assert!(!sent(&f)[0].5);
}

/// T-VM-19d: `h` at or above `hy`: no block.
#[test]
fn vm_later_no_block() {
    let main = format!("@0 any time; @1 from height {}", TIP + 40_000);
    let f = open_fx(
        Spec::kind(1, "deposits", &main).with_variant(1, VAR_26, &[("0.02000000", 2)]),
        1,
        "1.5",
    );
    let v = f.view();
    assert!(v.lead.ends_with(END_D), "{}", v.lead);
    assert!(v.block.is_none());
    assert!(v.cont.enabled);
}

/// VM-2 K2 and K3 inside the lead: T-VM-19g, T-VM-41, T-VM-42, T-VM-43.
#[test]
fn vm_inside_lead_calendar_forms() {
    let h1 = TIP + 1 + 52_560;
    let h2 = TIP + 30_000;
    let cases: Vec<(String, String, String, String, &str)> = vec![
        (
            format!("{}; @1 from 2030-03-01", wait_only(52_560)),
            format!(
                "at {}, {} from now, or on 2030-03-01, whichever comes first",
                blk(h1),
                days(h1)
            ),
            format!(
                "I know my heir can spend this from {} or 2030-03-01, whichever comes first.",
                blk(h1)
            ),
            "Epoch I opens to your heirs on 2030-03-01, whatever the wait.".to_owned(),
            "",
        ),
        (
            format!(
                "{}; @1 from height {}; @1 from 2040-01-01",
                wait_only(52_560),
                fmt::int(h2 as i64)
            ),
            format!(
                "at {}, {} from now, or on 2040-01-01, whichever comes first",
                blk(h2),
                days(h2)
            ),
            format!(
                "I know my heir can spend this from {} or 2040-01-01, whichever comes first.",
                blk(h2)
            ),
            String::new(),
            "Epoch I opens to your heirs at ",
        ),
        (
            "@0 any time; @1 from 2040-01-01".to_owned(),
            "on 2040-01-01".to_owned(),
            "I know my heir can spend this from 2040-01-01.".to_owned(),
            "Epoch I opens to your heirs on 2040-01-01, whatever the wait.".to_owned(),
            "",
        ),
    ];
    for (main, after, tick, sentence, prefix) in cases {
        let mut f = open_fx(
            Spec::kind(1, "lead", &main).with_variant(1, VAR_26, &[("0.02000000", 2)]),
            1,
            "1.5",
        );
        let v = f.view();
        assert!(
            v.lead
                .ends_with(&format!(": they open to your heirs {after}.")),
            "{}",
            v.lead
        );
        let b = blockv(&v);
        assert_eq!(
            b.heading.as_deref(),
            Some(
                format!("These coins open to your heirs {after}, once moved into Epoch I").as_str()
            )
        );
        assert!(
            b.lines[0].starts_with(if sentence.is_empty() {
                prefix
            } else {
                &sentence
            }),
            "{:?}",
            b.lines
        );
        assert!(b.lines[0].contains(&format!(
            "Moved into this wallet, these coins open to your heirs {after}"
        )));
        assert_eq!(b.tick.as_ref().unwrap().label, tick);
        assert!(b.sentence.is_none());
        assert_eq!(gate(&f), (false, Some(T_AC_29.to_owned())));
        f.a.set_tick(true);
        assert_eq!(gate(&f), (true, None));
        f.build_ok();
        assert!(sent(&f)[0].5, "accept_deadline");
    }
}

/// T-VM-48 (K2), T-VM-49b: by heights alone `h >= hy` would give T-VM-19d and no block.
#[test]
fn vm_calendar_wallet_unknown_block() {
    let h = TIP + 1 + 52_560;
    let main = format!("{}; @1 from 2030-03-01", wait_only(52_560));
    let mut f = open_fx(
        Spec::kind(1, "deposits", &main).with_variant(1, VAR_26, &[("0.02000000", 2)]),
        1,
        "1.5",
    );
    let v = f.view();
    assert_eq!(
        v.lead,
        format!(
            "{}.",
            lead_a("0.02000000 sBTC", &vname(1, 26_280), 52_560, "Epoch I")
        )
    );
    let after = format!(
        "at {}, {} from now, or on 2030-03-01, whichever comes first",
        blk(h),
        days(h)
    );
    let b = blockv(&v);
    assert_eq!(b.heading.as_deref(), Some(t48("Epoch I", &after).as_str()));
    assert_eq!(
        b.lines,
        vec![format!(
            "Refugium cannot turn Epoch I's date into a block height, so it cannot tell whether this move opens these coins sooner. In Variant 1 these coins open to your heirs at {}. Moved into this wallet, these coins open to your heirs {after}.",
            when_h(opens(2, 26_280))
        )]
    );
    assert_eq!(
        b.tick.as_ref().unwrap().label,
        format!(
            "I know my heir can spend this from {} or 2030-03-01, whichever comes first.",
            blk(h)
        )
    );
    field_ok(&v);
    both_gate(&mut f);
    f.build_ok();
    assert!(!sent(&f)[0].5);
}

/// VM-2 `hv`: a `from <date>` lock in V's reading leaves `hv` none.
#[test]
fn vm_variant_calendar_hv_none() {
    let h = TIP + 1 + 52_560;
    let vpaths = format!("{}; @1 from 2030-03-01", wait_only(26_280));
    let mut f = open_fx(
        Spec::kind(1, "deposits", MAIN_52)
            .with_main(&[("0.35000000", 10)])
            .with_variant(1, &vpaths, &[("0.02000000", 2)]),
        1,
        "1.5",
    );
    assert_eq!(
        notice(&f, 1).body,
        t14("0.37000000 sBTC"),
        "T-VM-14, not T-VM-11"
    );
    let v = f.view();
    assert_eq!(
        v.lead,
        format!("{}.", lead_b("0.02000000 sBTC", &vname(1, 26_280), 52_560))
    );
    let b = blockv(&v);
    assert_eq!(
        b.heading.as_deref(),
        Some(t48("Epoch I", &after_k1(h)).as_str())
    );
    assert_eq!(b.lines, vec![t49a(&after_k1(h))]);
    assert_eq!(b.tick.as_ref().unwrap().label, tick_k1(h));
    both_gate(&mut f);
}

/// T-VM-39n: epoch e has no date to name (and the label-not-read case).
#[test]
fn vm_open_epoch_without_a_proven_open_path_requires_review() {
    for main in [wait_only(52_560), "weird path".to_owned()] {
        let mut f = open_fx(
            Spec::kind(0, "open", &main).with_variant(1, VAR_26, &[("0.02000000", 2)]),
            1,
            "1.5",
        );
        let v = f.view();
        let b = blockv(&v);
        assert!(b.sentence.is_none());
        assert!(b.tick.is_some());
        assert!(!v.lead.contains("as soon as the move confirms"));
        assert!(!v.cont.enabled);
        f.a.set_tick(true);
        assert!(f.view().cont.enabled);
    }
}

/// T-VM-42n: epoch e has no date to name; no bracket when `hv` is below `h`.
#[test]
fn vm_inside_lead_no_date_text() {
    let h = TIP + 1 + 52_560;
    let mut s =
        Spec::kind(1, "lead", &wait_only(52_560)).with_variant(1, VAR_26, &[("0.02000000", 2)]);
    s.d = FirstEpoch::None;
    s.o = FirstEpoch::Epoch(1);
    let f = open_fx(s, 1, "1.5");
    let v = f.view();
    let b = blockv(&v);
    assert_eq!(
        b.heading.as_deref(),
        Some(
            format!(
                "These coins open to your heirs {}, once moved into Epoch I",
                after_k1(h)
            )
            .as_str()
        )
    );
    assert_eq!(
        b.lines,
        vec![format!(
            "Moved into this wallet, these coins open to your heirs {}.",
            after_k1(h)
        )]
    );
    assert_eq!(b.tick.as_ref().unwrap().label, tick_k1(h));
}

/// STOP-VM-4: when the moved coins' opening cannot be told (K4).
#[test]
fn vm_cannot_tell_block() {
    const HEAD: &str = "Review when your heirs could spend coins moved into Epoch I";
    const BODY: &str = "Refugium cannot determine the exact opening from these locks. Your heirs may be able to spend the coins as soon as the move confirms.";
    let h30 = fmt::int((TIP + 30_000) as i64);
    let mains: Vec<(String, bool)> = vec![
        (VAR_SECONDS.to_owned(), false),
        (format!("{VAR_SECONDS}; @1 from height {h30}"), false),
        (
            "@0 any time; @1 from 2033-05-18 and each UTXO's confirmation + 52,560 blocks"
                .to_owned(),
            true,
        ),
        ("weird path".to_owned(), false),
    ];
    for (main, wait_lead) in mains {
        let mut f = open_fx(
            Spec::kind(1, "deposits", &main).with_variant(1, VAR_26, &[("0.02000000", 2)]),
            1,
            "1.5",
        );
        assert!(notice(&f, 1).button.enabled, "{main}");
        let v = f.view();
        let want = if wait_lead {
            lead_b("0.02000000 sBTC", &vname(1, 26_280), 52_560)
        } else {
            lead_c("0.02000000 sBTC", &vname(1, 26_280))
        };
        assert_eq!(v.lead, format!("{want}."), "{main}");
        let b = blockv(&v);
        assert_eq!(b.heading.as_deref(), Some(HEAD));
        assert_eq!(b.lines, vec![BODY.to_owned()]);
        assert_eq!(b.tick.as_ref().unwrap().label, T_VM_55);
        field_ok(&v);
        let caption = &v.picture.as_ref().unwrap().after_caption;
        if main.contains("from 2033-05-18 and") {
            assert!(caption.contains("2033-05-18") && caption.contains("52,560 blocks"));
        } else {
            assert_eq!(
                caption,
                "Refugium cannot tell when these coins open to your heirs."
            );
        }
        assert!(v.details.iter().all(|r| r.label != "Their new wait ends"));
        both_gate(&mut f);
        f.build_ok();
        assert!(!sent(&f)[0].5);
    }
    // (5) inside the lead: the tick alone.
    let mut f = open_fx(
        Spec::kind(1, "lead", VAR_SECONDS).with_variant(1, VAR_26, &[("0.02000000", 2)]),
        1,
        "1.5",
    );
    let v = f.view();
    let b = blockv(&v);
    assert_eq!(b.heading.as_deref(), Some(HEAD));
    assert_eq!(b.lines, vec![BODY.to_owned()]);
    assert!(b.sentence.is_none());
    assert_eq!(b.tick.as_ref().unwrap().label, T_VM_55);
    assert_eq!(gate(&f), (false, Some(T_AC_29.to_owned())));
    f.a.set_tick(true);
    assert_eq!(gate(&f), (true, None));
    f.build_ok();
    assert!(sent(&f)[0].5);
    // (6) a no-wait variant: T-VM-19c then T-VM-19d, no block.
    let f = open_fx(
        Spec::kind(1, "deposits", VAR_SECONDS).with_variant(1, "@0 any time", &[("0.02000000", 2)]),
        1,
        "1.5",
    );
    let v = f.view();
    assert_eq!(
        v.lead,
        format!("{}{END_D}", lead_c("0.02000000 sBTC", "Variant 1, no wait"))
    );
    assert!(v.block.is_none());
}

/// VM-6, the Continue paragraph (plan row): only the first applicable reason.
#[test]
fn vmp_continue_off_reasons() {
    use refugium_node::job::JobKind;
    // (1) a job runs and a block is unsatisfied.
    let mut f = open_fx(
        Spec::kind(0, "open", &dated(52_560, 300_000)).with_variant(
            1,
            VAR_26,
            &[("0.02000000", 2)],
        ),
        1,
        "1.5",
    );
    let ticket = f.node.begin_job(JobKind::Build).unwrap();
    let v = f.view();
    assert!(!v.cont.enabled);
    assert_eq!(v.cont.reason.as_deref(), f.node.job_line());
    f.node.finish_job(
        ticket,
        refugium_node::job::JobEnd {
            reply: None,
            tip: None,
        },
    );
    // (2) the sentence unmatched, then the inside-the-lead box unticked.
    assert_eq!(gate(&f), (false, Some(T_AC_25.to_owned())));
    let f2 = open_fx(
        Spec::kind(1, "lead", MAIN_52).with_variant(1, VAR_26, &[("0.02000000", 2)]),
        1,
        "1.5",
    );
    assert_eq!(gate(&f2), (false, Some(T_AC_29.to_owned())));
    // (3) the block satisfied, the fee at or above the amount: T-VM-33.
    let mut f3 = open_fx(
        Spec::kind(0, "open", &dated(52_560, 300_000))
            .with_variant(1, VAR_26, &[("0.00002000", 2)])
            .with_real(),
        1,
        "100",
    );
    f3.a.edit_sentence(T_AC_22);
    assert_eq!(
        gate(&f3),
        (
            false,
            Some("Continue turns on when the fee is below the amount.".to_owned())
        )
    );
    // (4) no block, a refused fee rate: the Fee rate refusal text.
    let mut f4 = fx(board());
    f4.open(1);
    let _ = f4.a.edit_fee("0");
    let v = f4.view();
    assert!(!v.cont.enabled);
    assert!(v.fee.refusal.is_some());
    assert_eq!(v.cont.reason, v.fee.refusal);
}

// ---- group D: Continue's Build job ----------------------------------------------------------

const T_VM_34: &str = "Variant 1 holds no confirmed coins to move now. Press Recheck balance on the wallet screen to read again.";
const T_VM_35: &str = "Refugium Wallet built a transaction that does not match what this screen shows, so it did not keep it. Nothing was saved.";

/// The two confirmed coins A (0.001) and B (0.0005) of variant 1.
fn ab() -> Spec {
    Spec::kind(1, "deposits", MAIN_52).with_variant(
        1,
        VAR_26,
        &[("0.00100000", 2), ("0.00050000", 3)],
    )
}

/// VM-7 step 2, VM-5 orders 2 and 3: d(k) refused at Continue, then o(k) refused with e < d(k).
#[test]
fn vm_build_d_refused() {
    let mut f = open_fx(board(), 1, "1.5");
    f.api.set(
        FirstEpoch::Refused("mr: no".to_owned()),
        FirstEpoch::Epoch(1),
    );
    f.script_continue(None);
    f.go().unwrap();
    assert!(sent(&f).is_empty(), "no api::address call");
    assert!(f.a.left(), "wallet (k, e) shows");
    let b = notice(&f, 1).button;
    assert!(!b.enabled);
    assert_eq!(b.reason.as_deref(), Some(T_WS_19));
    assert!(b.panel);
    // o(k) refused while e < d(k).
    let mut f = open_fx(
        Spec::kind(1, "lead", MAIN_52)
            .with_main(&[("0.35000000", 10)])
            .with_variant(1, VAR_26, &[("0.02000000", 2)]),
        1,
        "1.5",
    );
    f.a.set_tick(true);
    f.api.set(
        FirstEpoch::Epoch(2),
        FirstEpoch::Refused("mr: no".to_owned()),
    );
    f.script_continue(None);
    f.go().unwrap();
    assert!(sent(&f).is_empty());
    assert!(f.a.left());
    let b = notice(&f, 1).button;
    assert!(!b.enabled);
    assert!(b.panel, "mr's panel");
}

#[test]
fn vm_build_set_changed_needs_fresh_consent() {
    let mut f = open_fx(
        Spec::kind(1, "deposits", &dated(52_560, TIP + 26_000)).with_variant(
            1,
            VAR_26,
            &[("0.01000000", 20_000), ("0.01000000", 1)],
        ),
        1,
        "1.5",
    );
    both_gate(&mut f);
    // Keep only the youngest coin. The risk changes from some sooner to all sooner.
    let reduced = vec![f.outs[1].clone()];
    send_support::script_tip(&f.sc);
    f.sc.reply_text(
        refugium_node::core::Method::ListUnspent,
        &balance_support::unspent(&reduced),
    );
    f.go().unwrap();
    let v = f.view();
    assert_eq!(v.changed, Some(T_AC_33));
    assert!(!blockv(&v).tick.as_ref().unwrap().ticked);
    field_ok(&v);
    both_gate(&mut f);
}

/// The coins the latest Continue found stay in their blocks when the tip moves.
#[test]
fn vm_build_set_changed_keeps_the_heights() {
    let mut f = open_fx(
        Spec::kind(1, "deposits", &dated(52_560, TIP + 26_000)).with_variant(
            1,
            VAR_26,
            &[("0.01000000", 20_000), ("0.01000000", 1)],
        ),
        1,
        "1.5",
    );
    both_gate(&mut f);
    let reduced = vec![f.outs[1].clone()];
    let go = |f: &mut Fx, blocks: u64, outs: &[String]| {
        f.sc.reply(
            refugium_node::core::Method::GetBlockchainInfo,
            watch_support::tip_reply(blocks, TIP_TIME),
        );
        f.sc.reply_text(
            refugium_node::core::Method::ListUnspent,
            &balance_support::unspent(outs),
        );
        f.go().unwrap();
    };
    go(&mut f, TIP, &reduced);
    let lines = blockv(&f.view()).lines.clone();
    both_gate(&mut f);
    // Ten blocks later nothing is left to move: the tip is new, the coin's block is not.
    go(&mut f, TIP + 10, &[]);
    assert_eq!(f.view().result, vec![T_VM_34.to_owned()]);
    assert_eq!(blockv(&f.view()).lines, lines);
}

/// The same for a Balance read that lands while step 1 is open (opening the wallet starts
/// one): what was confirmed was about the coins shown then.
#[test]
fn vm_read_under_step1_needs_fresh_consent() {
    let mut f = open_fx(
        Spec::kind(1, "deposits", &dated(52_560, TIP + 26_000)).with_variant(
            1,
            VAR_26,
            &[("0.01000000", 20_000), ("0.01000000", 1)],
        ),
        1,
        "1.5",
    );
    both_gate(&mut f);
    // The same coins read again: nothing he confirmed changed, he is not asked again.
    let all = f.outs.clone();
    land_read(&mut f, TIP, &all);
    assert_eq!(gate(&f), (true, None));
    assert_eq!(f.view().changed, None);
    // The oldest coin was spent elsewhere: from some sooner to all sooner.
    let reduced = vec![f.outs[1].clone()];
    land_read(&mut f, TIP, &reduced);
    let v = f.view();
    assert_eq!(v.changed, Some(T_AC_33));
    assert!(!blockv(&v).tick.as_ref().unwrap().ticked);
    field_ok(&v);
    both_gate(&mut f);
}

/// A Balance read of `outs` at `height` lands under the open step 1, as `read_ended` does it.
fn land_read(f: &mut Fx, height: u64, outs: &[String]) {
    let before = f.a.consent_basis(&f.b, &f.m, &f.node);
    f.sc.clear();
    balance_support::script_read(
        &f.sc,
        height,
        &balance_support::unspent(outs),
        &balance_support::balances("0.00000000", "0.00000000"),
    );
    f.b.read(
        &f.m,
        &mut f.node,
        &mut f.sc.clone(),
        &watch_support::CLOCK,
        balance_support::AT,
        &f.api,
    )
    .unwrap();
    f.a.read_landed(&before, &f.b, &f.m, &f.node);
    f.sc.clear();
}

/// VM-7 step 3: the move set changed since step 1 was drawn.
#[test]
fn vm_build_set_changed() {
    let mut f = open_fx(ab(), 1, "1.5");
    assert_eq!(f.view().details[0].value, "0.00150000 sBTC");
    let reduced = vec![f.outs[0].clone()];
    send_support::script_tip(&f.sc);
    f.sc.reply_text(
        refugium_node::core::Method::ListUnspent,
        &balance_support::unspent(&reduced),
    );
    f.go().unwrap();
    assert!(sent(&f).is_empty(), "no api::address call");
    let v = f.view();
    assert_eq!(v.changed, Some(T_AC_33));
    assert!(v.step2.is_none());
    assert_eq!(
        v.details[0].value, "0.00100000 sBTC",
        "step 1 redrawn for {{A}}"
    );
}

/// VM-7 step 3: nothing left to move.
#[test]
fn vm_build_empty_set() {
    let mut f = open_fx(ab(), 1, "1.5");
    send_support::script_tip(&f.sc);
    f.sc.reply_text(
        refugium_node::core::Method::ListUnspent,
        &balance_support::unspent(&[]),
    );
    f.go().unwrap();
    assert!(sent(&f).is_empty());
    assert_eq!(f.view().result, vec![T_VM_34.to_owned()]);
}

/// VM-7 steps 3 to 5 and the plan legs: the call is exact.
#[test]
fn vm_build_call_exact() {
    let mut s = Spec::kind(1, "deposits", MAIN_52)
        .with_main(&[("0.00300000", 3)])
        .with_variant(
            1,
            VAR_26,
            &[("0.00100000", 2), ("0.00050000", 3), ("0.00020000", 0)],
        )
        .with_variant(2, VAR_26, &[("0.00400000", 2)]);
    s.change_coins = vec![(1, "0.00030000".to_owned(), 2)];
    let mut f = open_fx(s, 1, "1.5");
    // outputs: M = 1, A = 2, B = 3, C = 4 (unconfirmed), V2 = 5, change-chain coin = 6.
    f.build_ok();
    assert!(
        f.a.at_step2(),
        "{:?} {:?}",
        f.a.view(&f.b, &f.m, &f.node).map(|v| v.result),
        (
            f.a.left(),
            f.b.epoch_values(&f.m, &f.node).is_some(),
            f.m.kept(&f.node).is_some()
        )
    );
    let (_, p) = send_support::funded_call(&f.sc);
    let mut spent: Vec<(String, u64)> = p["inputs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| {
            (
                i["txid"].as_str().unwrap().to_owned(),
                i["vout"].as_u64().unwrap(),
            )
        })
        .collect();
    spent.sort();
    let mut want = vec![
        (send_support::txid(2), 0),
        (send_support::txid(3), 0),
        (send_support::txid(6), 0),
    ];
    want.sort();
    assert_eq!(spent, want, "A, B and the change-chain coin only");
    assert_eq!(p["outputs"], serde_json::json!([{ TARGET: "0.00180000" }]));
    assert_eq!(p["options"]["add_inputs"], serde_json::json!(false));
    assert_eq!(
        p["options"]["subtractFeeFromOutputs"],
        serde_json::json!([0])
    );
    assert!(
        p["options"].get("changeAddress").is_none(),
        "no changeAddress"
    );
    assert!(
        p["options"].get("changePosition").is_none(),
        "no changePosition"
    );
    assert_eq!(
        p["options"]["fee_rate"],
        serde_json::json!(refugium_view::send::fee_string(
            refugium_view::send::parse_fee("1.5").unwrap()
        ))
    );
    assert!(
        !f.sc
            .calls()
            .contains(&refugium_node::core::Method::GetAddressInfo)
    );
    assert_eq!(sent(&f), vec![(1, 0, None, false, 180, false)]);
    // The destination is derived from wallet (0, 1)'s own receive descriptor, never a variant's.
    let derived: Vec<_> = balance_support::calls_with(&f.sc, 0)
        .into_iter()
        .filter(|(_, m, _)| *m == refugium_node::core::Method::DeriveAddresses)
        .collect();
    assert!(!derived.is_empty(), "the target address was derived");
    for (_, _, params) in &derived {
        assert_eq!(params[0], serde_json::json!(main_parent(1)));
    }
}

/// VM-7 step 2, F6: the kind changed between step 1 and Continue (and, plan leg, a block mined
/// with the same kind does not stop Build).
#[test]
fn vm_build_kind_changed() {
    let mut f = open_fx(board(), 1, "1.5");
    assert!(f.view().block.is_none());
    f.api.set(FirstEpoch::Epoch(2), FirstEpoch::Epoch(1));
    f.script_continue(None);
    f.go().unwrap();
    assert!(sent(&f).is_empty(), "no api::address call");
    let v = f.view();
    assert_eq!(v.changed, Some(T_AC_33));
    let t = blockv(&v).tick.as_ref().expect("the inside-the-lead block");
    assert!(!t.ticked, "the box is unticked");
    // Plan leg: a block mined, the same kind.
    let mut f = open_fx(board(), 1, "1.5");
    let outs = f.outs.clone();
    let set = f.move_set();
    let decoded = f.good_decoded(&set);
    f.script_continue_at(TIP + 5, Some((&outs, &set, &decoded)));
    f.go().unwrap();
    assert!(
        f.a.at_step2(),
        "Build is not stopped: {:?}",
        f.view().result
    );
    assert_eq!(f.view().changed, None);
}

/// A Continue reads a later tip and every screen takes it. The coins stay in the blocks they were
/// confirmed in, so no opening moves later: the grid's, and the variant's on the wallet screen.
#[test]
fn continue_at_a_later_tip_keeps_the_opening_heights() {
    const LATER: u64 = 1_000;
    let spec = Spec::kind(1, "deposits", MAIN_52)
        .with_main(&[("0.30000000", 10), ("0.01000000", 0)])
        .with_variant(1, VAR_26, &[("0.02000000", 2)]);
    let mut f = open_fx(spec.clone(), 1, "1.5");
    let grid = |f: &Fx| f.b.grid_read(&f.m, &f.node).expect("a grid read");
    let first = |f: &Fx| {
        let read = grid(f);
        let built = refugium_view::dashboard::grid::Grid::build(&read);
        built
            .cell(0, 1)
            .expect("the cell")
            .first
            .expect("an opening")
            .f
    };
    assert_eq!(first(&f), opens(2, 26_280));
    // What Core lists at the later tip: every confirmed coin with that many more confirmations.
    let mut then = spec;
    then.main_coins[0].1 += LATER;
    then.variants[0].coins[0].1 += LATER;
    let outs = outputs_of(&then);
    let set = f.move_set();
    let decoded = f.good_decoded(&set);
    f.script_continue_at(TIP + LATER, Some((&outs, &set, &decoded)));
    f.go().unwrap();
    assert_eq!(grid(&f).epochs.blocks, TIP + LATER, "the held tip moved");
    assert_eq!(first(&f), opens(2, 26_280), "the opening did not");
    // As a new read at that tip has them; an unconfirmed coin stays unconfirmed.
    let confirmations: Vec<u64> = grid(&f)
        .wallets
        .iter()
        .flat_map(|w| w.coins.iter().map(|c| c.confirmations))
        .collect();
    assert_eq!(confirmations, [10 + LATER, 0, 2 + LATER]);
}

/// VM-7 step 6: a decoded transaction with a second output is not kept.
#[test]
fn vm_build_decoded_mismatch_stops() {
    let mut f = open_fx(board(), 1, "1.5");
    let outs = f.outs.clone();
    let set = f.move_set();
    let mut decoded = f.good_decoded(&set);
    decoded.push((
        "tb1qvj940lnx02qk7hn75gm4rx3ldxaeg9wfdpsngxmav0eftcy2t5gsy43far",
        "0.00000001".to_owned(),
    ));
    f.script_continue(Some((&outs, &set, &decoded)));
    f.go().unwrap();
    assert!(!f.a.at_step2());
    assert!(f.a.psbt().is_none(), "no PSBT kept");
    assert_eq!(f.view().result, vec![T_VM_35.to_owned()]);
    assert_eq!(f.view().fee.text, "1.5", "the fee rate is kept");
}

/// Bug hunt 2026-11-25 r2 F1: a decoded move-in PSBT whose one output, to the right address, is
/// smaller than the set's sum less Core's `fee` (the rest would go to fees unshown), or whose
/// inputs' amounts differ from `listunspent`'s, is not kept.
#[test]
fn vm_build_decoded_fee_lie_stops() {
    for case in ["output short of the fee", "inputs other than listunspent's"] {
        let mut f = open_fx(board(), 1, "1.5");
        let outs = f.outs.clone();
        let set = f.move_set();
        let mut decoded = f.good_decoded(&set);
        let mut decoded_set = set.clone();
        if case == "output short of the fee" {
            let sum: u64 = set.iter().map(|(_, v)| *v).sum();
            decoded[0].1 = core_amount(sum - 141 - 10_000);
        } else {
            // Both the inputs and the output 10,000 sat larger: the sum balances, the inputs
            // do not match the coins Build gave.
            decoded_set[0].1 += 10_000;
            let sum: u64 = decoded_set.iter().map(|(_, v)| *v).sum();
            decoded[0].1 = core_amount(sum - 141);
        }
        f.script_continue(None);
        f.sc.reply_text(
            refugium_node::core::Method::ListUnspent,
            &balance_support::unspent(&outs),
        );
        f.sc.reply(
            refugium_node::core::Method::DeriveAddresses,
            serde_json::json!([TARGET]),
        );
        f.sc.reply_text(
            refugium_node::core::Method::GetReceivedByAddress,
            "0.00000000",
        );
        let psbt = f.set_psbt(&decoded, &decoded_set);
        send_support::script_funded_psbt(&f.sc, "0.00000141", -1, &psbt);
        f.script_decode_set(&decoded, &decoded_set);
        f.go().unwrap();
        assert!(!f.a.at_step2(), "{case}");
        assert!(f.a.psbt().is_none(), "{case}: no PSBT kept");
        assert_eq!(f.view().result, vec![T_VM_35.to_owned()], "{case}");
    }
}

/// Bug hunt 2026-11-25 fix review r3 F1: the move-in checks the PSBT bytes it holds, not only
/// `decodepsbt`'s account of them, which here always describes the honest move to the target.
#[test]
fn vm_build_psbt_bytes_lie_stops() {
    const FOREIGN: &str = "tb1qcx9zanxhty5avfx29364025ljm3kxtvs925s5v38ks03ut5x6g2qat8hrp";
    for case in ["honest", "bytes pay another address", "bytes hide a fee"] {
        let mut f = open_fx(board(), 1, "1.5");
        let outs = f.outs.clone();
        let set = f.move_set();
        let decoded = f.good_decoded(&set);
        let mut lie = decoded.clone();
        let sum: u64 = set.iter().map(|(_, v)| *v).sum();
        match case {
            "bytes pay another address" => lie[0].0 = FOREIGN,
            "bytes hide a fee" => lie[0].1 = core_amount(sum - 141 - 10_000),
            _ => {}
        }
        f.script_continue(None);
        f.sc.reply_text(
            refugium_node::core::Method::ListUnspent,
            &balance_support::unspent(&outs),
        );
        f.sc.reply(
            refugium_node::core::Method::DeriveAddresses,
            serde_json::json!([TARGET]),
        );
        f.sc.reply_text(
            refugium_node::core::Method::GetReceivedByAddress,
            "0.00000000",
        );
        let psbt = f.set_psbt(&lie, &set);
        send_support::script_funded_psbt(&f.sc, "0.00000141", -1, &psbt);
        f.script_decode_set(&decoded, &set);
        f.go().unwrap();
        if case == "honest" {
            assert!(f.a.at_step2(), "{case}: {:?}", f.view().result);
            assert_eq!(
                f.a.psbt(),
                Some(psbt.as_slice()),
                "{case}: the bytes are held"
            );
            continue;
        }
        assert!(!f.a.at_step2(), "{case}");
        assert!(f.a.psbt().is_none(), "{case}: no PSBT kept");
        assert_eq!(f.view().result, vec![T_VM_35.to_owned()], "{case}");
    }
}

/// VM-7 closing paragraph: a Core refusal is R9's text; any other error keeps step 1.
#[test]
fn vm_core_refusal_shown() {
    use refugium_node::core::{Failure, Method};
    let mut f = open_fx(board(), 1, "1.5");
    let outs = f.outs.clone();
    send_support::script_tip(&f.sc);
    f.sc.reply_text(Method::ListUnspent, &balance_support::unspent(&outs));
    f.sc.reply(Method::DeriveAddresses, serde_json::json!([TARGET]));
    f.sc.reply_text(Method::GetReceivedByAddress, "0.00000000");
    f.sc.fail(
        Method::WalletCreateFundedPsbt,
        balance_support::rpc(-4, "The transaction amount is too small to pay the fee"),
    );
    f.go().unwrap();
    assert_eq!(
        f.view().result,
        vec![
            "The payment was not built: The transaction amount is too small to pay the fee"
                .to_owned()
        ]
    );
    assert_eq!(f.view().fee.text, "1.5", "the fee rate is kept");
    // Plan leg: a transport error on decodepsbt.
    let mut f = open_fx(board(), 1, "1.5");
    send_support::script_tip(&f.sc);
    f.sc.reply_text(Method::ListUnspent, &balance_support::unspent(&outs));
    f.sc.reply(Method::DeriveAddresses, serde_json::json!([TARGET]));
    f.sc.reply_text(Method::GetReceivedByAddress, "0.00000000");
    let set = f.move_set();
    let psbt = f.set_psbt(&f.good_decoded(&set), &set);
    send_support::script_funded_psbt(&f.sc, "0.00000141", -1, &psbt);
    f.sc.fail(Method::DecodePsbt, Failure::Http { status: 503 });
    f.go().unwrap();
    // A transport error is the node's own row (R1): the node is Not reachable, step 1 is not
    // drawn (as Send's Build, send_node_not_reachable_drops_unsaved) and nothing was kept.
    assert_eq!(f.node.state().name(), "Node not reachable");
    assert!(f.a.view(&f.b, &f.m, &f.node).is_none());
    assert!(!f.a.at_step2());
}

/// VM-7 step 1 (plan row): a node that is not synced stops Build.
#[test]
fn vmp_build_not_synced() {
    let mut f = open_fx(board(), 1, "1.5");
    f.sc.reply(
        refugium_node::core::Method::GetBlockchainInfo,
        watch_support::chain_info("signet", 10, 20, watch_support::NOW, TIP_TIME),
    );
    let before = f.sc.calls().len();
    f.go().unwrap();
    let r = f.view().result;
    assert_eq!(
        r,
        ["Your node is still syncing (block 10 of 20). Press Continue when it has caught up."]
    );
    assert!(sent(&f).is_empty());
    assert_eq!(
        f.sc.calls()[before..],
        [refugium_node::core::Method::GetBlockchainInfo],
        "no listunspent and no api::address call"
    );
}

// ---- group F: step 2, after a save ----------------------------------------------------------

/// VM-8 first paragraph, the Review, the save lines and the way back (plan row).
#[test]
fn vmp_step2_lines() {
    use refugium_view::action::Back;
    use refugium_view::create::SaveResult;
    let home = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("refugium-view-vm-{}", std::process::id()));
    std::fs::create_dir_all(&home).unwrap();
    let mut f = open_fx(board(), 1, "1.5");
    f.api.warnings = vec!["M-08: a hand-out line".to_owned()];
    f.build_ok();
    let v = f.view();
    let s = v.step2.expect("step 2");
    assert_eq!(s.source, "Epoch I · Variant 1");
    // Canvas C1 (boards win): Inputs, the outputs, the fee.
    assert_eq!(s.lines[0], "Inputs: 1, 0.02000000 sBTC");
    assert_eq!(
        s.lines[1],
        format!("{TARGET}: 0.01999859 sBTC (Owner and heir or emergency key, Epoch I)")
    );
    assert_eq!(s.lines[2], "Fee: 0.00000141 sBTC");
    assert_eq!(
        s.lines.last().unwrap(),
        &refugium_view::send::not_signed(&["Owner".to_owned()])
    );
    assert!(
        s.panel
            .panel()
            .lines()
            .iter()
            .any(|l| l.text.contains("M-08")),
        "mr's panel holds the hand-out's lines"
    );
    assert_eq!(s.save_label, "Save unsigned PSBT…");
    assert!(s.saved.is_empty());
    assert_eq!(s.back, "Back to What changes");
    // Before a save: step 1 with the fee rate kept, the PSBT dropped.
    assert_eq!(f.a.back(), Back::Step1);
    assert!(f.view().step2.is_none());
    assert_eq!(f.view().fee.text, "1.5");
    // After a save.
    f.build_ok();
    let path = home.join("unsigned.psbt");
    let _ = std::fs::remove_file(&path);
    assert!(matches!(f.a.save(&path, false), SaveResult::Saved));
    let s = f.view().step2.unwrap();
    assert_eq!(
        s.saved,
        vec![
            refugium_view::send::saved_to(&path.display().to_string()),
            refugium_view::send::SAME_COINS_TEXT.to_owned()
        ]
    );
    assert!(
        s.saved
            .iter()
            .all(|l| !l.contains("no room for more notes")),
        "no T-PN-07"
    );
    assert_eq!(s.back, "Back to Epoch I");
    assert_eq!(f.a.back(), Back::Wallet);
    // (b) epoch e open: mr's panel holds M-03 and M-04; (c) inside the lead: M-06.
    for (kind, main, warnings) in [
        (
            "open",
            dated(52_560, 300_000),
            vec!["M-03: warn", "M-04: warn"],
        ),
        ("lead", MAIN_52.to_owned(), vec!["M-06: warn"]),
    ] {
        let e = if kind == "open" { 0 } else { 1 };
        let mut f = open_fx(
            Spec::kind(e, kind, &main).with_variant(1, VAR_26, &[("0.02000000", 2)]),
            1,
            "1.5",
        );
        f.api.warnings = warnings.iter().map(|w| (*w).to_owned()).collect();
        if kind == "open" {
            f.a.edit_sentence(T_AC_22);
        } else {
            f.a.set_tick(true);
        }
        f.build_ok();
        let s = f.view().step2.expect("step 2");
        for w in &warnings {
            assert!(
                s.panel.panel().lines().iter().any(|l| l.text.contains(w)),
                "{w}"
            );
        }
    }
}

/// VM-9 first bullet (plan row): a save changes nothing on the wallet screen.
#[test]
fn vmp_after_save_keeps_notice() {
    let home = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("refugium-view-vm2-{}", std::process::id()));
    std::fs::create_dir_all(&home).unwrap();
    let mut f = open_fx(board(), 1, "1.5");
    let before = f.notices().unwrap();
    f.build_ok();
    let path = home.join("unsigned2.psbt");
    let _ = std::fs::remove_file(&path);
    let _ = f.a.save(&path, false);
    let _ = f.a.back();
    let after = f.notices().unwrap();
    assert_eq!(after.notices.len(), 1);
    assert_eq!(after.header_line, before.header_line);
    assert_eq!(after.notices[0].body, before.notices[0].body);
    assert!(after.notices[0].button.enabled, "the button stays on");
}

/// F11: no step asks for a seed phrase, plate or key; the only api calls are address and the
/// epoch calls.
#[test]
fn vm_no_seed_prompt() {
    use refugium_node::core::Method;
    let mut f = open_fx(board(), 1, "1.5");
    *f.api.epoch_calls.lock().unwrap() = 0;
    let before = f.sc.calls().len();
    let v1 = f.view();
    // Step 1's entry fields: Fee rate, and the acknowledgement's own (none here).
    assert!(v1.block.is_none());
    f.build_ok();
    assert!(f.view().step2.is_some());
    assert_eq!(*f.api.epoch_calls.lock().unwrap(), 2, "d(k) and o(k) only");
    assert_eq!(sent(&f).len(), 1, "one api::address call");
    let allowed = [
        Method::GetBlockchainInfo,
        Method::DeriveAddresses,
        Method::GetReceivedByAddress,
        Method::ListUnspent,
        Method::WalletCreateFundedPsbt,
        Method::DecodePsbt,
    ];
    for m in &f.sc.calls()[before..] {
        assert!(allowed.contains(m), "{m:?}");
    }
}

/// VM-2 erratum: V's reading of a real mr variant label, whose `row: ...` part is not a path.
#[test]
fn vm_notice_real_label() {
    let f = fx(Spec::kind(1, "deposits", MAIN_52)
        .with_main(&[("0.35000000", 10)])
        .with_variant(
            1,
            &format!("{VAR_26}; row: keep keep"),
            &[("0.02000000", 2)],
        ));
    let n = notice(&f, 1);
    assert_eq!(
        n.heading,
        format!(
            "This epoch also holds 0.02000000 sBTC in {}, which this version does not show",
            vname(1, 26_280)
        )
    );
    assert_eq!(
        n.body,
        t11(
            26_280,
            52_560,
            opens(2, 26_280),
            "0.37000000 sBTC",
            ", before any coins here"
        )
    );
}

/// VM-6 item 1: an opening that equals `hy` is not drawn as "later".
#[test]
fn vm_same_opening_not_later() {
    let paths = format!("@0 any time; @1 from height {}", TIP + 40_000);
    let mut f = fx(Spec::kind(1, "deposits", &paths)
        .with_main(&[("0.35000000", 10)])
        .with_variant(1, &paths, &[("0.02000000", 2)]));
    f.open(1);
    let lead = f.view().lead;
    assert!(!lead.ends_with(END_D), "{lead}");
}

/// T-VM-19i: an opening that equals `hy`, the ending and no block.
#[test]
fn vm_same_opening_19i() {
    let h = TIP + 40_000;
    let paths = format!("@0 any time; @1 from height {h}");
    let mut f = fx(Spec::kind(1, "deposits", &paths)
        .with_main(&[("0.35000000", 10)])
        .with_variant(1, &paths, &[("0.02000000", 2)]));
    f.open(1);
    let lead = f.view().lead;
    let end = format!(
        ": they open to your heirs no sooner than they do now, at {}.",
        when_h(h)
    );
    assert!(lead.ends_with(&end), "{lead}");
}

#[test]
fn deep_review_funded_variant_has_both_locks() {
    let paths = "@0 any time; @1 each UTXO's confirmation + 52,560 blocks and from 2033-05-18";
    let mut f = fx(Spec::kind(1, "deposits", MAIN_52)
        .with_main(&[("0.35000000", 10)])
        .with_variant(1, paths, &[("0.02000000", 10)]));
    let ns = f.notices().unwrap();
    assert!(
        ns.notices[0].button.enabled,
        "the funded variant action must be reachable"
    );
    f.open(1);
    let p = f.view().picture.unwrap();
    assert_eq!(p.before_head, "Before, in Variant 1");
    assert_ne!(
        p.before_caption, "Open to your heirs now",
        "the 52,560-block wait and the 2033 calendar floor are both still unmet"
    );
}

#[test]
fn move_in_continue_rechecks_the_variant_source() {
    let f = open_fx(
        Spec::kind(1, "deposits", MAIN_52)
            .with_main(&[("0.35000000", 10)])
            .with_variant(
                1,
                "@1 each UTXO's confirmation + 26,280 blocks",
                &[("0.02000000", 2)],
            ),
        1,
        "1.5",
    );
    assert_eq!(
        gate(&f),
        (false, Some(refugium_view::send::NO_ANYTIME_TEXT.to_owned()))
    );
}

#[test]
fn move_in_does_not_sweep_to_an_output_marked_change() {
    let mut f = open_fx(board(), 1, "1.5");
    let set = f.move_set();
    let decoded = f.good_decoded(&set);
    f.script_continue_change(TIP, Some((&f.outs, &set, &decoded)), 0);
    f.go().unwrap();
    assert!(!f.a.at_step2());
    assert!(f.a.psbt().is_none());
    assert_eq!(f.view().result, vec![T_VM_35.to_owned()]);
}
