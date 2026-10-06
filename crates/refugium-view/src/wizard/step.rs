//! The wizard's nine steps, its detail levels and its template presets
//! (UI §8 table and header switch; plan U3).

/// One step of the create wizard (UI §8's table, in its order).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Step {
    /// 1. Setup: network, preset or Manual, the slot table.
    Setup,
    /// 2. People and roles: seats pick seeds, heirs' card modes.
    PeopleRoles,
    /// 3. Seeds and keys: the seed sitting and the exports.
    SeedsKeys,
    /// 4. Check and mint.
    CheckMint,
    /// 5. Plate plan: the kits.
    PlatePlan,
    /// 6. Engrave: the public plates.
    Engrave,
    /// 7. Closing sitting.
    ClosingSitting,
    /// 8. Register signers; makes the setup live (UI §8.2).
    RegisterSigners,
    /// 9. First address.
    FirstAddress,
}

impl Step {
    /// Every step, in order.
    pub const ALL: [Step; 9] = [
        Step::Setup,
        Step::PeopleRoles,
        Step::SeedsKeys,
        Step::CheckMint,
        Step::PlatePlan,
        Step::Engrave,
        Step::ClosingSitting,
        Step::RegisterSigners,
        Step::FirstAddress,
    ];

    /// The step's number, 1 to 9.
    pub fn number(self) -> u8 {
        self as u8 + 1
    }

    /// The step numbered `n` (1 to 9).
    pub fn from_number(n: u8) -> Option<Step> {
        Step::ALL.get(usize::from(n.checked_sub(1)?)).copied()
    }

    /// Its position in [`Step::ALL`].
    pub fn index(self) -> usize {
        self as usize
    }

    /// The numeral the step rail draws, as the approved mockup does. Visual
    /// only: what is spoken names a step by [`Step::number`] (owner decision
    /// 2026-10-06: "say 'Step 2' wherever text is spoken").
    pub fn numeral(self) -> &'static str {
        ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX"][self.index()]
    }

    /// The step's name, verbatim from UI §8's table ("Screen" column).
    pub fn title(self) -> &'static str {
        match self {
            Step::Setup => "Setup",
            Step::PeopleRoles => "People and roles",
            Step::SeedsKeys => "Seeds and keys",
            Step::CheckMint => "Check and mint",
            Step::PlatePlan => "Plate plan",
            Step::Engrave => "Engrave",
            Step::ClosingSitting => "Closing sitting",
            Step::RegisterSigners => "Register signers",
            Step::FirstAddress => "First address",
        }
    }

    /// The step after this one.
    pub fn next(self) -> Option<Step> {
        Step::from_number(self.number() + 1)
    }

    /// The step before this one.
    pub fn prev(self) -> Option<Step> {
        Step::from_number(self.number() - 1)
    }
}

/// The header switch (UI §8): Guided (default), Advanced, Manual.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DetailLevel {
    /// The default.
    #[default]
    Guided,
    /// Adds the numbers and the slot table, and offers mr's consents (plan A9a).
    Advanced,
    /// Write your own template; the library checks admission (plan A9a).
    Manual,
}

impl DetailLevel {
    /// Every level, in the switch's order.
    pub const ALL: [DetailLevel; 3] = [
        DetailLevel::Guided,
        DetailLevel::Advanced,
        DetailLevel::Manual,
    ];

    /// The label, verbatim from UI §8.
    pub fn label(self) -> &'static str {
        match self {
            DetailLevel::Guided => "Guided",
            DetailLevel::Advanced => "Advanced",
            DetailLevel::Manual => "Manual",
        }
    }

    /// Whether this level shows Advanced's numbers and offers its consents.
    /// Manual is a superset of Advanced (UI §8 step 2: "only in Advanced or
    /// Manual").
    pub fn at_least_advanced(self) -> bool {
        self != DetailLevel::Guided
    }

    /// Its position in [`DetailLevel::ALL`].
    pub fn index(self) -> usize {
        self as usize
    }
}

/// mr's template presets (UI §8 step 1; mr1 spec §7 `create`, "Template presets").
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Preset {
    /// `owner-heir`.
    OwnerHeir,
    /// `2of3-heir`.
    TwoOfThreeHeir,
    /// `3of5-2heirs`.
    ThreeOfFiveTwoHeirs,
}

impl Preset {
    /// Every preset, in mr's order.
    pub const ALL: [Preset; 3] = [
        Preset::OwnerHeir,
        Preset::TwoOfThreeHeir,
        Preset::ThreeOfFiveTwoHeirs,
    ];

    /// mr's name for the preset: `wsh` by default, `-tr` in Advanced (UI §8 step 1).
    pub fn mr_name(self, taproot: bool) -> String {
        let base = match self {
            Preset::OwnerHeir => "owner-heir",
            Preset::TwoOfThreeHeir => "2of3-heir",
            Preset::ThreeOfFiveTwoHeirs => "3of5-2heirs",
        };
        if taproot {
            format!("{base}-tr")
        } else {
            base.to_owned()
        }
    }
}
