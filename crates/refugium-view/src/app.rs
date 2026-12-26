//! The shell's state: the profile list, the open profile and the route (UI §6).

use crate::profile::ProfileView;
use crate::route::Route;
use crate::texts;
/// The kits page's words (kits spec 5), for the window, which links no words crate of its own.
pub use refugium_words::kits as kits_words;
pub use refugium_words::kits_care as kits_care_words;

/// Why a navigation was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavError {
    /// The route needs an open profile and none is open.
    NoProfile,
    /// No profile at that index.
    UnknownProfile,
}

/// The footer (UI §6): node state, the network band when not mainnet, and the
/// tagline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FooterView {
    /// The node's state.
    pub node_label: String,
    /// The network band's text; `None` on mainnet.
    pub band: Option<String>,
    /// "Cold keys stay on your signers and plates".
    pub tagline: &'static str,
}

/// The shell's whole state. Screens render it; every rule is here, not in them.
#[derive(Clone, Debug)]
pub struct AppView {
    profiles: Vec<ProfileView>,
    active: Option<usize>,
    route: Route,
    /// The screen shown when the Node screen opened ("Continue to <place>").
    node_opened_from: Option<Route>,
    /// The screen an unbuilt page (the tour, a manual or glossary page,
    /// "Finding your way") was opened from; Close returns there (SP-13).
    page_history: Vec<Route>,
    /// Whether Settings was opened before entering the wallet dashboard.
    settings_from_start: bool,
    /// The page the Kits page was opened from; Close and Esc return there.
    kits_from: Route,
    /// The wallet (k, e) the wallet screen shows (SP-5).
    wallet: Option<WalletRef>,
    /// Whether Send was opened from a wallet screen (its crumb has a fourth
    /// part and Back returns there) rather than from the dashboard.
    send_from_wallet: bool,
    /// Whether the wallet screen was opened with Receive pressed (SP-9).
    receive_pressed: bool,
}

/// The wallet (k, e) of refuge `refuge` (`<R>`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalletRef {
    /// The refuge's shape number.
    pub k: usize,
    /// The epoch.
    pub e: u64,
    /// `<R>`: the refuge's name as written.
    pub refuge: String,
}

impl WalletRef {
    /// `<E>` (SP-2): "Origin" or "Epoch <numeral>".
    pub fn epoch(&self) -> String {
        crate::dashboard::format::epoch_title(self.e)
    }

    /// `<GLOSS e>` (SP-2): "<E> (epoch e in mr)".
    pub fn gloss(&self) -> String {
        texts::gloss(&self.epoch(), self.e)
    }
}

fn is_help_page(route: Route) -> bool {
    matches!(
        route,
        Route::Tour | Route::ManualPage | Route::GlossaryPage | Route::FindingYourWay
    )
}

impl AppView {
    /// The start screen over these profiles.
    pub fn new(profiles: Vec<ProfileView>) -> Self {
        AppView {
            profiles,
            active: None,
            route: Route::Start,
            node_opened_from: None,
            page_history: Vec::new(),
            settings_from_start: false,
            kits_from: Route::RailPlates,
            wallet: None,
            send_from_wallet: false,
            receive_pressed: false,
        }
    }

    /// Every profile, in order.
    pub fn profiles(&self) -> &[ProfileView] {
        &self.profiles
    }

    /// The open profile.
    pub fn active_profile(&self) -> Option<&ProfileView> {
        self.active.and_then(|i| self.profiles.get(i))
    }

    /// The open profile's index.
    pub fn active_index(&self) -> Option<usize> {
        self.active
    }

    /// Where the shell is.
    pub fn route(&self) -> Route {
        self.route
    }

    /// Open a profile, landing on its Overview.
    ///
    /// TODO(plan A5): unlocking the profile's encrypted file (its passphrase uses
    /// the secret widget, plan U1 and addendum P-12) comes before this.
    pub fn select_profile(&mut self, index: usize) -> Result<(), NavError> {
        if index >= self.profiles.len() {
            return Err(NavError::UnknownProfile);
        }
        self.active = Some(index);
        self.route = Route::Overview;
        Ok(())
    }

    /// Go to a route.
    pub fn navigate(&mut self, route: Route) -> Result<(), NavError> {
        if route.needs_profile() && self.active.is_none() {
            return Err(NavError::NoProfile);
        }
        // The Node screen records the screen it opened from; opened again
        // while it is shown (the start-up try ending on it), the place stays
        // (D24-E32 (1)).
        if route == Route::Node && self.route != Route::Node {
            self.node_opened_from = Some(self.route);
        }
        // Send reached again by the Node screen's Continue keeps where it came from (W-I3).
        let send_via_node = self.route == Route::Node && self.node_opened_from == Some(Route::Send);
        if route == Route::Send && !send_via_node {
            self.send_from_wallet = self.route == Route::Wallet && self.wallet.is_some();
        }
        // A page reached again by the Node screen's Continue keeps the place it was opened from.
        let page_via_node = self.route == Route::Node && self.node_opened_from == Some(route);
        if route == Route::RailKits && route != self.route && !page_via_node {
            self.kits_from = self.route;
        }
        if route == Route::RailSettings && route != self.route && !page_via_node {
            let returning_from_help = matches!(self.route, Route::ManualPage | Route::GlossaryPage)
                && self.page_history.last().copied() == Some(Route::RailSettings);
            if !returning_from_help {
                self.settings_from_start = self.route == Route::Start;
            }
        }
        if route != self.route
            && !page_via_node
            && matches!(
                route,
                Route::Tour | Route::FindingYourWay | Route::ManualPage | Route::GlossaryPage
            )
        {
            if !is_help_page(self.route) {
                self.page_history.clear();
                self.page_history.push(self.route);
            } else if let Some(index) = self.page_history.iter().position(|&page| page == route) {
                self.page_history.truncate(index);
            } else {
                self.page_history.push(self.route);
            }
        }
        self.route = route;
        self.receive_pressed = false;
        Ok(())
    }

    /// Where Close and Esc go from an unbuilt page (SP-13): the dashboard from a
    /// rail page and from "How Refugium works"; the page it was opened from
    /// otherwise. `None` on any other screen.
    pub fn close_target(&self) -> Option<Route> {
        match self.route {
            Route::RailSettings if self.settings_from_start => Some(Route::Start),
            Route::RailKits => Some(self.kits_from),
            Route::RailPlates | Route::RailSigners | Route::RailSettings => Some(Route::Dashboard),
            Route::Tour | Route::ManualPage | Route::GlossaryPage | Route::FindingYourWay => Some(
                self.page_history
                    .last()
                    .copied()
                    .unwrap_or(Route::Dashboard),
            ),
            _ => None,
        }
    }

    /// Close (or Esc) on an unbuilt page; false on any other screen.
    pub fn close_page(&mut self) -> bool {
        match self.up_target() {
            Some(to) => self.navigate(to).is_ok(),
            None => false,
        }
    }

    /// Where "Continue to <place>" goes, and its label (UI §4.2.1
    /// "Connected"): the screen shown when the Node screen opened; any
    /// screen but these, the start screen.
    pub fn continue_to(&self) -> (Route, String) {
        match self.node_opened_from {
            Some(Route::CreateSetup) => (Route::CreateSetup, texts::CONTINUE_CREATE.to_owned()),
            Some(Route::Restore) => (Route::Restore, texts::CONTINUE_RESTORE.to_owned()),
            Some(Route::Dashboard) => (Route::Dashboard, texts::CONTINUE_DASHBOARD.to_owned()),
            Some(Route::Send) => (Route::Send, texts::CONTINUE_SEND.to_owned()),
            // The wallet's own action screens return to the wallet (W-I1).
            Some(Route::Wallet | Route::Refresh | Route::MoveForward | Route::MoveIn)
                if self.wallet.is_some() =>
            {
                let w = self.wallet.as_ref();
                let label = w.map_or_else(String::new, |w| {
                    refugium_words::variants::continue_to_2(&w.refuge, w.epoch())
                });
                (Route::Wallet, label)
            }
            Some(Route::RailPlates) => (Route::RailPlates, texts::CONTINUE_PLATES.to_owned()),
            Some(Route::RailSigners) => (Route::RailSigners, texts::CONTINUE_SIGNERS.to_owned()),
            Some(Route::RailSettings) => (Route::RailSettings, texts::CONTINUE_SETTINGS.to_owned()),
            // The pages the rail counts as its places (W-I1): back to the page itself.
            Some(
                r @ (Route::ManualPage
                | Route::GlossaryPage
                | Route::FindingYourWay
                | Route::Tour
                | Route::RailKits),
            ) => (r, refugium_words::variants::continue_to_3(r.label())),
            _ => (Route::Start, texts::CONTINUE_START.to_owned()),
        }
    }

    /// Whether the screen shown carries the icon rail (SP-3): the dashboard,
    /// Receive, Send and the rail's pages; the Node screen only when it was
    /// opened from one of those. Start, Create and Restore never.
    pub fn rail_shown(&self) -> bool {
        fn opened(r: Route) -> bool {
            matches!(
                r,
                Route::Dashboard
                    | Route::Wallet
                    | Route::Refresh
                    | Route::MoveForward
                    | Route::MoveIn
                    | Route::Send
                    | Route::RailPlates
                    | Route::RailSigners
                    | Route::RailSettings
                    | Route::RailKits
                    | Route::Tour
                    | Route::FindingYourWay
                    | Route::ManualPage
                    | Route::GlossaryPage
            )
        }
        match self.route {
            Route::RailSettings => !self.settings_from_start,
            _ if is_help_page(self.route)
                || (self.route == Route::Node
                    && self.node_opened_from.is_some_and(is_help_page)) =>
            {
                self.page_history.first().is_some_and(|origin| {
                    opened(*origin) && !(*origin == Route::RailSettings && self.settings_from_start)
                })
            }
            Route::Node if self.node_opened_from == Some(Route::RailSettings) => {
                !self.settings_from_start
            }
            Route::Node => self.node_opened_from.is_some_and(opened),
            r => opened(r),
        }
    }

    /// The rail's selected item (0 Dashboard, 1 Plates, 2 Signers, 3 Node,
    /// 4 Settings): wallet and action screens mark Dashboard.
    pub fn rail_selected(&self) -> usize {
        match self.route {
            Route::RailPlates | Route::RailKits => 1,
            Route::RailSigners => 2,
            Route::Node => 3,
            Route::RailSettings => 4,
            // A manual or glossary page marks the item of the page it came from.
            Route::ManualPage | Route::GlossaryPage => match self.page_history.last().copied() {
                Some(Route::RailPlates) => 1,
                Some(Route::RailSettings) => 4,
                _ => 0,
            },
            _ => 0,
        }
    }

    /// Open wallet (k, e) of refuge `refuge` (the one open-wallet entry a cell's
    /// click, Enter or Space uses, SP-6).
    pub fn open_wallet(&mut self, k: usize, e: u64, refuge: &str) {
        self.wallet = Some(WalletRef {
            k,
            e,
            refuge: refuge.to_owned(),
        });
        self.route = Route::Wallet;
        self.receive_pressed = false;
    }

    /// Open wallet (k, e) with Receive pressed (SP-9: the picker's rows and a one-refuge
    /// Receive). The press itself is the wallet screen's.
    pub fn open_wallet_receive(&mut self, k: usize, e: u64, refuge: &str) {
        self.open_wallet(k, e, refuge);
        self.receive_pressed = true;
    }

    /// Whether the wallet screen was opened with Receive pressed and not left since.
    pub fn receive_pressed(&self) -> bool {
        self.receive_pressed
    }

    /// The wallet the wallet screen shows.
    pub fn wallet(&self) -> Option<&WalletRef> {
        self.wallet.as_ref()
    }

    /// The crumb of the screen shown (SP-5): "All refuges › <R> › <E>", with
    /// Send's fourth part when Send was opened from a wallet; empty on any
    /// other screen.
    pub fn crumb(&self) -> Vec<String> {
        let Some(w) = self.wallet.as_ref() else {
            return Vec::new();
        };
        let mut v = vec![texts::ALL_REFUGES.to_owned(), w.refuge.clone(), w.epoch()];
        match self.route {
            Route::Wallet => v,
            Route::Send if self.send_from_wallet => {
                v.push(texts::SEND_TITLE.to_owned());
                v
            }
            Route::Refresh => {
                v.push(crate::action::REFRESH_TITLE.to_owned());
                v
            }
            Route::MoveForward => {
                v.push(crate::action::MOVE_TITLE.to_owned());
                v
            }
            Route::MoveIn => {
                v.push(crate::variants::BUTTON_LABEL.to_owned());
                v
            }
            _ => Vec::new(),
        }
    }

    /// Whether Send was opened from a wallet screen.
    pub fn send_from_wallet(&self) -> bool {
        self.send_from_wallet
    }

    /// Esc, and Back on Send: one level up (SP-5): an action screen to its
    /// wallet screen, a wallet screen to the dashboard, a rail target or the
    /// Node screen reached from the rail to the dashboard, an unbuilt page as
    /// its Close. `None` on the dashboard and on any screen with no level up.
    pub fn up_target(&self) -> Option<Route> {
        match self.route {
            Route::Wallet => Some(Route::Dashboard),
            Route::Refresh | Route::MoveForward | Route::MoveIn => Some(Route::Wallet),
            Route::Send if self.send_from_wallet => Some(Route::Wallet),
            Route::Send => Some(Route::Dashboard),
            Route::Node if self.rail_shown() => Some(Route::Dashboard),
            _ => self.close_target(),
        }
    }

    /// Close the profile and go back to the start screen.
    pub fn back_to_start(&mut self) {
        self.active = None;
        self.route = Route::Start;
        // Nothing of the closed Refugium's screens stays for the next one to read.
        self.wallet = None;
        self.send_from_wallet = false;
        self.receive_pressed = false;
        self.node_opened_from = None;
        self.page_history.clear();
        self.settings_from_start = false;
    }

    /// Whether the window shows the open profile's chrome (the sidebar with the
    /// profile's name and network, and the footer). Only a route that needs a
    /// profile does; the start screen's own flows (open a setup from its
    /// plates, report a lost computer) belong to no profile (UI §4.2: nothing
    /// crosses profiles), so they show none, not a closed profile's (R1-I2).
    pub fn shows_profile_chrome(&self) -> bool {
        self.route.needs_profile() && self.active_profile().is_some()
    }

    /// The footer, while a profile is open.
    pub fn footer(&self) -> Option<FooterView> {
        let p = self.active_profile()?;
        Some(FooterView {
            node_label: p.node().footer_label(),
            band: p.band_label(),
            tagline: texts::FOOTER_TAGLINE,
        })
    }
}
