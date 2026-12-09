//! RW-1 port shim: the Template-flow entry points the ported tests used, on the plane.
//!
//! `Entry::Preset` and its `choose_preset` family went with RW-1 (SH-1a): a preset is now a
//! refuge added on Start. The calls here keep the ported tests' bodies readable; each is one or
//! two plane calls. `choose_preset` and `select_preset_for_sitting` ensure the preset's refuge is
//! in the Shape (they never remove it); `toggle_extra_preset` is `start_toggle_preset`.
#![allow(dead_code)]

use refugium_view::create::CreateModel;
use refugium_view::dashboard::format::Dating;

pub trait PortCompat {
    fn preset_added(&self, name: &str) -> bool;
    fn choose_preset(&mut self, name: &str) -> bool;
    fn select_preset_for_sitting(&mut self, name: &str) -> bool;
    fn toggle_extra_preset(&mut self, name: &str) -> bool;
    fn includes_extra_preset(&self, name: &str) -> bool;
    /// The first added preset, in the order added (the old "chosen preset").
    fn preset(&self) -> Option<&'static str>;
    /// Template flow's "Build my own" entry: the plane is the default, nothing to choose.
    fn choose_build_my_own(&mut self) -> bool;
}

impl PortCompat for CreateModel {
    fn preset_added(&self, name: &str) -> bool {
        self.preset_cards(Dating::Unknown)
            .into_iter()
            .any(|(c, added)| added && c.name == name)
    }
    fn choose_preset(&mut self, name: &str) -> bool {
        self.preset_added(name) || self.start_toggle_preset(name).is_ok()
    }
    fn select_preset_for_sitting(&mut self, name: &str) -> bool {
        self.choose_preset(name)
    }
    fn toggle_extra_preset(&mut self, name: &str) -> bool {
        self.start_toggle_preset(name).is_ok()
    }
    fn includes_extra_preset(&self, name: &str) -> bool {
        self.preset_added(name)
    }
    fn preset(&self) -> Option<&'static str> {
        self.preset_cards(Dating::Unknown)
            .into_iter()
            .find(|(_, added)| *added)
            .map(|(c, _)| c.name)
    }
    fn choose_build_my_own(&mut self) -> bool {
        true
    }
}
