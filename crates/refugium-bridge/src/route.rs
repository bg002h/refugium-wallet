//! Where the shell can be (UI §6).

/// A place in the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Route {
    /// The start screen: pick a profile, open a setup from its plates, or report
    /// a lost or compromised Refugium computer.
    Start,
    /// Sidebar: Overview (the dashboard, UI §7; plan U2).
    Overview,
    /// Sidebar: Receive.
    Receive,
    /// Sidebar: Epochs.
    Epochs,
    /// Sidebar: Setups.
    Setups,
    /// Sidebar: Plates & kits.
    PlatesKits,
    /// Sidebar: Signers.
    Signers,
    /// Sidebar: Recovery manual (plan U5).
    RecoveryManual,
    /// The create wizard (UI §8; plan U3).
    CreateWizard,
    /// Start screen: open a setup from its plates (UI §12; plan U6).
    OpenFromPlates,
    /// Start screen: report a lost or compromised Refugium computer (UI §7; plan U6).
    ReportCompromise,
    /// Start screen: "Connect to your node", the Node screen (UI §4.2.1; lane D23).
    Node,
    /// Start screen: "Create a setup", the round's Create (UI §8.3; lane D23,
    /// D23-3). The stand-in wizard stays at [`Route::CreateWizard`].
    CreateSetup,
    /// Start screen: "Open a setup from its plates", the round's Restore (UI
    /// §12.1; lane D23, D23-4). The stand-in flow stays at
    /// [`Route::OpenFromPlates`].
    Restore,
    /// The dashboard (SP-6; UI §12.2 Balance is its panel), opened from Restore step 6's
    /// Continue at Watching.
    Dashboard,
    /// The round's Send (UI §12.3, the button on Balance; lane D23, D23-7).
    Send,
    /// The icon rail's Plates page (SP-3). The old `PlatesKits` stand-in stays.
    RailPlates,
    /// The icon rail's Signers page (SP-3). The old `Signers` stand-in stays.
    RailSigners,
    /// The icon rail's Settings page (SP-3).
    RailSettings,
    /// The Kits page (kits spec 5.1), opened by the button "Kits"; the rail shows Plates.
    RailKits,
    /// "How Refugium works" (SP-6, SP-13): the unbuilt tour.
    Tour,
    /// "Finding your way" (SP-13), opened from the tour page.
    FindingYourWay,
    /// The unbuilt Recovery manual page (SP-13). The old `RecoveryManual`
    /// sidebar stand-in stays.
    ManualPage,
    /// The unbuilt glossary page (SP-13).
    GlossaryPage,
    /// A wallet screen (SP-5, SP-8): wallet (k, e) of a refuge, reached from the
    /// dashboard's cell. Its body is phase B's.
    Wallet,
    /// Refresh the wait, step 1 "What changes" of wallet (k, e) (SP-11).
    Refresh,
    /// Move forward, step 1 "What changes" of wallet (k, e) (SP-11).
    MoveForward,
    /// Move them into this wallet, step 1 of a variant's move-in (S-8).
    MoveIn,
}

impl Route {
    /// Every route, in declaration order: the app's own screen list (UI
    /// D24-E31's Tab rows, REQUIRED (b)).
    pub const ALL: [Route; 28] = [
        Route::Start,
        Route::Overview,
        Route::Receive,
        Route::Epochs,
        Route::Setups,
        Route::PlatesKits,
        Route::Signers,
        Route::RecoveryManual,
        Route::CreateWizard,
        Route::OpenFromPlates,
        Route::ReportCompromise,
        Route::Node,
        Route::CreateSetup,
        Route::Restore,
        Route::Dashboard,
        Route::Send,
        Route::RailPlates,
        Route::RailSigners,
        Route::RailSettings,
        Route::RailKits,
        Route::Tour,
        Route::FindingYourWay,
        Route::ManualPage,
        Route::GlossaryPage,
        Route::Wallet,
        Route::Refresh,
        Route::MoveForward,
        Route::MoveIn,
    ];

    /// The sidebar, in the spec's order (UI §6).
    pub const SIDEBAR: [Route; 7] = [
        Route::Overview,
        Route::Receive,
        Route::Epochs,
        Route::Setups,
        Route::PlatesKits,
        Route::Signers,
        Route::RecoveryManual,
    ];

    /// The route's label.
    pub fn label(self) -> &'static str {
        match self {
            Route::Start => "Start",
            Route::Overview => "Overview",
            Route::Receive => "Receive",
            Route::Epochs => "Epochs",
            Route::Setups => "Setups",
            Route::PlatesKits => "Plates & kits",
            Route::Signers => "Signers",
            Route::RecoveryManual => "Recovery manual",
            Route::CreateWizard => "New setup",
            Route::OpenFromPlates => "Open a setup from its plates",
            Route::ReportCompromise => "Report a lost or compromised Refugium computer",
            Route::Node => "Node",
            Route::CreateSetup => "Create a setup",
            Route::Restore => "Open a setup from its plates",
            Route::Dashboard => "Dashboard",
            Route::Send => "Send",
            Route::RailPlates => "Plates",
            Route::RailSigners => "Signers",
            Route::RailSettings => "Settings",
            Route::RailKits => "Kits",
            Route::Tour => "How Refugium works",
            Route::FindingYourWay => "Finding your way",
            Route::ManualPage => "Recovery manual",
            Route::GlossaryPage => "Glossary",
            Route::Wallet => "Wallet",
            Route::Refresh => "Refresh the wait",
            Route::MoveForward => "Move forward",
            Route::MoveIn => refugium_words::variants::BUTTON_LABEL,
        }
    }

    /// Whether the route needs an open profile.
    pub fn needs_profile(self) -> bool {
        !matches!(
            self,
            Route::Start
                | Route::OpenFromPlates
                | Route::ReportCompromise
                | Route::Node
                | Route::CreateSetup
                | Route::Restore
                | Route::Dashboard
                | Route::Send
                | Route::RailPlates
                | Route::RailSigners
                | Route::RailSettings
                | Route::RailKits
                | Route::Tour
                | Route::FindingYourWay
                | Route::ManualPage
                | Route::GlossaryPage
                | Route::Wallet
                | Route::Refresh
                | Route::MoveForward
                | Route::MoveIn
        )
    }
}
