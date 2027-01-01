//! The Node screen's controller (plan lane D23, D23-2; UI §4.2.1): binds
//! refugium-node's [`Node`] to `NodeBridge`. Every rule and text is
//! refugium-node's; this module converts and forwards, and runs each Connect
//! on a worker thread (addendum G-6), its result coming back on the UI
//! thread. It has no timer: a Connect runs only at the start-up try, the
//! Node screen's Connect and a Retry.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::mpsc::{Receiver, Sender, channel};

use refugium_node::checks::{self, ConnectOutcome};
use refugium_node::cookie::{self, CookieEnv, Os};
use refugium_node::core::Core;
use refugium_node::discover::{self, Candidate, Discovery, Host};
use refugium_node::job::JobKind;
use refugium_node::node::{Kind, Network, Node, NodeState, NodeValues, SystemClock, Ticket};
use refugium_node::remembered::PathStore;

use refugium_view::route::Route;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::shell::{self, SharedView};
use crate::ui::{AppWindow, BalanceBridge, NodeBridge};
use crate::{diag, worker};

/// Makes the Core one node job uses, from the values it uses ("Which values
/// a job uses"; plan "Test seams", *The node*).
pub type NodeFactory = Box<dyn Fn(&NodeValues) -> Box<dyn Core + Send>>;

struct NodeCtl {
    node: Node,
    factory: NodeFactory,
    view: SharedView,
    /// Called after every change of the node (a job begun or ended), on the
    /// UI thread: the round's other screens refresh their gates (D23-3).
    listeners: Vec<Rc<dyn Fn()>>,
    /// The Connect running on the worker, until its result arrives.
    pending: Option<Ticket>,
    /// That Connect was started on the Node screen (its Connect or Retry):
    /// when it gives Synced while the Node screen is shown, the focus moves
    /// to "Continue to <place>" (UI §4.2.1 "Connected", D24-E32 (2)).
    pending_on_node: bool,
    /// Where the remembered cookie files are kept (`child.rs` sets the
    /// config folder's file for a real node only).
    store: Option<Box<dyn PathStore>>,
    tx: Sender<ConnectOutcome>,
    rx: Receiver<ConnectOutcome>,
    /// What discovery reads of the computer (R2); none for a test's node.
    host: Option<Box<dyn Host>>,
    /// Told the search's result, on the UI thread.
    discovery_done: Option<Box<dyn FnOnce(Discovery)>>,
    discovery_tx: Sender<Discovery>,
    discovery_rx: Receiver<Discovery>,
}

type Shared = Rc<RefCell<NodeCtl>>;

/// The session's node, shared with the round's other screens (D23-3 on):
/// they start their jobs on it and are told when it changes.
#[derive(Clone)]
pub struct NodeHandle {
    ctl: Shared,
    app: slint::Weak<AppWindow>,
}

impl NodeHandle {
    /// Run `f` on the node and the factory of the Core each job uses.
    pub fn with<R>(&self, f: impl FnOnce(&mut Node, &NodeFactory) -> R) -> R {
        let mut guard = self.ctl.borrow_mut();
        let ctl = &mut *guard;
        f(&mut ctl.node, &ctl.factory)
    }

    /// Read the node.
    pub fn with_ref<R>(&self, f: impl FnOnce(&Node) -> R) -> R {
        f(&self.ctl.borrow().node)
    }

    /// The remembered cookie files' store (UI §4.2.1 "Remembered cookie
    /// files", D24-E17): read once, before the start-up try.
    /// Without a store the list starts empty and nothing is written.
    pub fn set_cookie_paths(&self, store: Box<dyn PathStore>) {
        {
            let mut ctl = self.ctl.borrow_mut();
            let paths = store.load();
            let resolve = || resolve_default(&paths);
            ctl.node.load_remembered(paths.clone(), &resolve);
            ctl.store = Some(store);
        }
        if let Some(app) = self.app.upgrade() {
            refresh(&app, &self.ctl.borrow());
        }
    }

    /// What R2's discovery reads of this computer (the app sets the real one for a real node;
    /// without one no search runs).
    pub fn set_discovery_host(&self, host: Box<dyn Host>) {
        self.ctl.borrow_mut().host = Some(host);
    }

    /// Search this computer for nodes (R2): the candidates are gathered here, each is tried on a
    /// worker thread with today's checks and the genesis check, and `done` is told the result on
    /// the UI thread. Gives `false`, and never calls `done`, when no discovery host is set or the
    /// worker could not start.
    pub fn discover(&self, done: Box<dyn FnOnce(Discovery)>) -> bool {
        let Some(app) = self.app.upgrade() else {
            return false;
        };
        let (cores, candidates, network, tx) = {
            let mut guard = self.ctl.borrow_mut();
            let ctl = &mut *guard;
            let Some(host) = ctl.host.as_deref() else {
                return false;
            };
            let network = ctl.node.network();
            let candidates: Vec<Candidate> = discover::gather(
                network,
                ctl.node.remembered(),
                Os::this(),
                &CookieEnv::this(),
                &|p| p.exists(),
                host,
            );
            let cores: Vec<(Candidate, Box<dyn Core + Send>)> = candidates
                .iter()
                .map(|c| {
                    let values = NodeValues {
                        port: c.port,
                        cookie_file: c.cookie_file.clone(),
                        connect_cookie: None,
                    };
                    (c.clone(), (ctl.factory)(&values))
                })
                .collect();
            (cores, candidates, network, ctl.discovery_tx.clone())
        };
        let weak = app.as_weak();
        let spawned = worker::spawn_blocking(
            move || {
                let pool = std::sync::Mutex::new(cores);
                let make = move |v: &NodeValues| -> Box<dyn Core + Send> {
                    let mut pool = pool.lock().unwrap_or_else(|e| e.into_inner());
                    match pool
                        .iter()
                        .position(|(c, _)| c.cookie_file == v.cookie_file && c.port == v.port)
                    {
                        Some(i) => pool.swap_remove(i).1,
                        None => Box::new(Gone),
                    }
                };
                let d = discover::discover(network, &candidates, &make, &SystemClock);
                let _ = tx.send(d);
            },
            move |()| {
                if let Some(app) = weak.upgrade() {
                    app.global::<NodeBridge>().invoke_discovery_ended();
                }
            },
        );
        match spawned {
            Ok(()) => {
                self.ctl.borrow_mut().discovery_done = Some(done);
                true
            }
            Err(e) => {
                diag!("Discovery not started: {e:?}");
                false
            }
        }
    }

    /// Write the remembered cookie files (a node adopted by discovery moved its path to the top).
    pub fn persist_remembered(&self) {
        save_remembered(&self.ctl.borrow());
    }

    /// Call `f` after every change of the node.
    pub fn on_change(&self, f: Rc<dyn Fn()>) {
        self.ctl.borrow_mut().listeners.push(f);
    }

    /// The node changed (a job begun or ended): the Node screen and every
    /// listener refresh.
    pub fn changed(&self) {
        if let Some(app) = self.app.upgrade() {
            notify(&self.ctl, &app);
        }
    }
}

/// The Cookie file default, with the remembered cookie files (UI §4.2.1
/// Cookie file row, D24-E17; review r1 I-1).
fn resolve_default(remembered: &[PathBuf]) -> PathBuf {
    cookie::system_default_cookie_file_remembered(remembered)
}

/// Write the remembered list; a write that fails says nothing (UI §4.2.1
/// "Remembered cookie files"): the list stays in memory for the session.
fn save_remembered(ctl: &NodeCtl) {
    if let Some(store) = &ctl.store
        && let Err(e) = store.save(ctl.node.remembered())
    {
        diag!("cookie-paths not written: {e}");
    }
}

/// A Core that answers nothing: for a candidate the pool no longer holds.
struct Gone;

impl Core for Gone {
    fn read_cookie(
        &mut self,
    ) -> Result<refugium_node::cookie::Cookie, refugium_node::core::Failure> {
        Err(refugium_node::core::Failure::CookieMissing)
    }
    fn call(
        &mut self,
        _wallet: Option<&str>,
        _method: refugium_node::core::Method,
        _params: Vec<refugium_node::core::Value>,
    ) -> refugium_node::core::CallResult {
        Err(refugium_node::core::Failure::CookieMissing)
    }
    fn call_named(
        &mut self,
        _wallet: Option<&str>,
        _method: refugium_node::core::Method,
        _params: refugium_node::core::Map<String, refugium_node::core::Value>,
    ) -> refugium_node::core::CallResult {
        Err(refugium_node::core::Failure::CookieMissing)
    }
    fn check_cookie(&mut self) -> Result<(), refugium_node::core::Failure> {
        Err(refugium_node::core::Failure::CookieMissing)
    }
}

/// The networks Start offers a window for: every one this program offers but its own.
pub(crate) fn other_networks(network: Network, mainnet: bool) -> Vec<Network> {
    Network::offered(mainnet)
        .into_iter()
        .filter(|n| *n != network)
        .collect()
}

/// The network's name where the window carries it: none on Bitcoin's main network.
pub(crate) fn band(network: Network) -> &'static str {
    match network.kind() {
        Kind::Main => "",
        Kind::Signet | Kind::Testnet4 | Kind::Regtest => network.label(),
    }
}

/// A new window should start with the renderer that worked for this one.
pub(crate) fn install_network_launcher(app: &AppWindow, renderer: crate::launcher::Renderer) {
    let others = other_networks(Network::session(), refugium_node::node::MAINNET);
    let bridge = app.global::<NodeBridge>();
    let weak = app.as_weak();
    bridge.on_open_other_network(move |i| {
        let other = usize::try_from(i).ok().and_then(|i| others.get(i));
        if let (Some(app), Some(other)) = (weak.upgrade(), other) {
            let error = crate::launcher::open_network_window(*other, renderer)
                .err()
                .map(|e| format!("Could not open a {} window: {e}", other.label()))
                .unwrap_or_default();
            app.global::<NodeBridge>().set_launch_error(error.into());
        }
    });
}

/// The texts of the window that name its network.
pub(crate) fn set_network_texts(bridge: &NodeBridge<'_>, network: Network, mainnet: bool) {
    bridge.set_network_name(network.label().into());
    bridge.set_band(band(network).into());
    let others: Vec<slint::SharedString> = other_networks(network, mainnet)
        .into_iter()
        .map(|n| n.label().into())
        .collect();
    bridge.set_other_networks(slint::ModelRc::new(slint::VecModel::from(others)));
}

/// Install the Node screen's controller on the window. Makes no call.
pub fn install(app: &AppWindow, view: &SharedView, factory: NodeFactory) -> NodeHandle {
    let (tx, rx) = channel();
    let (discovery_tx, discovery_rx) = channel();
    let ctl: Shared = Rc::new(RefCell::new(NodeCtl {
        node: Node::new(Network::session(), resolve_default(&[])),
        factory,
        view: view.clone(),
        listeners: Vec::new(),
        pending: None,
        pending_on_node: false,
        store: None,
        tx,
        rx,
        host: None,
        discovery_done: None,
        discovery_tx,
        discovery_rx,
    }));
    let bridge = app.global::<NodeBridge>();
    set_network_texts(&bridge, Network::session(), refugium_node::node::MAINNET);

    let (c, w) = (ctl.clone(), app.as_weak());
    bridge.on_connect(move || {
        if let Some(app) = w.upgrade() {
            start(&c, &app, false);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    bridge.on_discovery_ended(move || {
        let (done, results): (_, Vec<Discovery>) = {
            let mut ctl = c.borrow_mut();
            let results = ctl.discovery_rx.try_iter().collect();
            (ctl.discovery_done.take(), results)
        };
        let _ = &w;
        if let Some(done) = done
            && let Some(d) = results.into_iter().next_back()
        {
            done(d);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    bridge.on_start_up(move || {
        if let Some(app) = w.upgrade() {
            start(&c, &app, true);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    bridge.on_edit_port(move |t| {
        {
            let mut ctl = c.borrow_mut();
            if ctl.node.port_field() != t.as_str() {
                ctl.node.edit_port(&t);
            }
        }
        if let Some(app) = w.upgrade() {
            refresh(&app, &c.borrow());
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    bridge.on_edit_cookie(move |t| {
        {
            let mut ctl = c.borrow_mut();
            if ctl.node.cookie_field() != t.as_str() {
                ctl.node.edit_cookie_file(&t);
            }
        }
        if let Some(app) = w.upgrade() {
            refresh(&app, &c.borrow());
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    bridge.on_use_path(move |p| {
        {
            let mut ctl = c.borrow_mut();
            if ctl.node.running().is_some() {
                return;
            }
            ctl.node.use_cookie_path(Path::new(p.as_str()));
        }
        if let Some(app) = w.upgrade() {
            refresh(&app, &c.borrow());
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    bridge.on_forget_path(move |p| {
        {
            let mut ctl = c.borrow_mut();
            if ctl.node.running().is_some() {
                return;
            }
            if ctl.node.forget_cookie_path(Path::new(p.as_str())) {
                save_remembered(&ctl);
            }
        }
        if let Some(app) = w.upgrade() {
            refresh(&app, &c.borrow());
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    bridge.on_continue_pressed(move || {
        if let Some(app) = w.upgrade() {
            continue_pressed(&c, &app);
        }
    });
    let (c, w) = (ctl.clone(), app.as_weak());
    bridge.on_job_ended(move || {
        if let Some(app) = w.upgrade() {
            connect_ended(&c, &app);
        }
    });
    refresh(app, &ctl.borrow());
    NodeHandle {
        ctl,
        app: app.as_weak(),
    }
}

/// Refresh the Node screen, then tell every listener.
fn notify(c: &Shared, app: &AppWindow) {
    refresh(app, &c.borrow());
    let listeners = c.borrow().listeners.clone();
    for l in listeners {
        l();
    }
}

/// Start a Connect: the start-up try, or the Node screen's Connect or Retry.
fn start(c: &Shared, app: &AppWindow, start_up: bool) {
    let (mut core, values, network, tx) = {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        let remembered = ctl.node.remembered().to_vec();
        let resolve = || resolve_default(&remembered);
        let begun = if start_up {
            ctl.node.begin_start_up(&resolve)
        } else {
            ctl.node.begin_connect(&resolve)
        };
        let ticket = match begun {
            Ok(t) => t,
            Err(e) => {
                diag!("Connect not started: {e:?}");
                return;
            }
        };
        let core = (ctl.factory)(ticket.values());
        let values = ticket.values().clone();
        let network = ticket.network();
        ctl.pending = Some(ticket);
        ctl.pending_on_node = !start_up && ctl.view.borrow().route() == Route::Node;
        (core, values, network, ctl.tx.clone())
    };
    notify(c, app);
    let weak = app.as_weak();
    let spawned = worker::spawn_blocking(
        move || {
            let out = if start_up {
                checks::connect_start_up(core.as_mut(), &values, network, &SystemClock)
            } else {
                checks::connect(core.as_mut(), &values, network, &SystemClock)
            };
            let _ = tx.send(out);
        },
        move |()| {
            if let Some(app) = weak.upgrade() {
                app.global::<NodeBridge>().invoke_job_ended();
            }
        },
    );
    if let Err(e) = spawned {
        diag!("Connect not started: {e:?}");
        let mut ctl = c.borrow_mut();
        if let Some(t) = ctl.pending.take() {
            ctl.node.abandon(t);
        }
        drop(ctl);
        notify(c, app);
    }
}

/// A Connect's result arrived (rows N2 to N5).
fn connect_ended(c: &Shared, app: &AppWindow) {
    let mut open_node_screen = false;
    let mut synced_from_node = false;
    {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        while let Ok(out) = ctl.rx.try_recv() {
            if let Some(t) = ctl.pending.take() {
                let synced = out.state == NodeState::Synced;
                let after = ctl.node.finish_connect(t, out);
                open_node_screen |= after.open_node_screen;
                if after.save_remembered {
                    save_remembered(ctl);
                }
                synced_from_node |= synced && ctl.pending_on_node;
                ctl.pending_on_node = false;
            }
        }
    }
    let view = c.borrow().view.clone();
    if open_node_screen {
        let ok = view.borrow_mut().navigate(Route::Node).is_ok();
        if ok {
            shell::refresh(app, &view.borrow());
        }
    }
    notify(c, app);
    // The focus moves only when the Node screen is shown as the Connect
    // gives Synced; after the holder has left it, no focus moves, then or
    // later (D24-E32 (2)).
    if synced_from_node && view.borrow().route() == Route::Node {
        let b = app.global::<NodeBridge>();
        b.set_focus_continue(b.get_focus_continue().wrapping_add(1));
    }
}

/// "Continue to <place>" (UI §4.2.1 "Connected"): open the screen shown when
/// the Node screen opened, then that screen's own opener (opening Balance or
/// Receive reads, §12.2). Create and Restore open at the step they kept (R-6:
/// not `RestoreBridge.opened()`, which would reset the step). No call of its
/// own.
fn continue_pressed(c: &Shared, app: &AppWindow) {
    let view = c.borrow().view.clone();
    let (to, _) = view.borrow().continue_to();
    let navigated = view.borrow_mut().navigate(to);
    if let Err(e) = navigated {
        diag!("Continue not opened: {e:?}");
        return;
    }
    shell::refresh(app, &view.borrow());
    let balance = app.global::<BalanceBridge>();
    match to {
        Route::Dashboard => balance.invoke_opened(),
        // Send is shown again as it was left (its wallet and what was typed): no reopen (W-I3).
        Route::Send => app.global::<crate::ui::SendBridge>().invoke_opened(),
        _ => {}
    }
}

/// Push the node's state into `NodeBridge`.
fn refresh(app: &AppWindow, ctl: &NodeCtl) {
    let n = &ctl.node;
    let b = app.global::<NodeBridge>();
    b.set_state_name(n.state().name().into());
    b.set_state_text(n.state().text().unwrap_or_default().into());
    b.set_show_retry(n.state().shows_retry());
    b.set_block_line(n.block_line().unwrap_or_default().into());
    b.set_synced(n.state() == &NodeState::Synced);
    let connecting = n.running() == Some(JobKind::Connect);
    b.set_connecting(connecting);
    // Any job, not a Connect only (FOLLOWUPS gui-d23-2-whole-diff-deferred-
    // minors M-3): the fields are disabled and its line shows (§4.2.1).
    b.set_job_running(n.running().is_some());
    b.set_job_line(n.job_line().unwrap_or_default().into());
    b.set_can_connect(n.can_connect());
    if b.get_port().as_str() != n.port_field() {
        b.set_port(n.port_field().into());
    }
    if b.get_cookie_file().as_str() != n.cookie_field() {
        b.set_cookie_file(n.cookie_field().into());
    }
    b.set_port_refusal(n.port_refusal().unwrap_or_default().into());
    b.set_port_note(n.port_note().unwrap_or_default().into());
    b.set_cookie_note(n.cookie_note().unwrap_or_default().into());
    b.set_challenge(n.challenge_line().unwrap_or_default().into());
    b.set_connected_line(n.connected_line().unwrap_or_default().into());
    b.set_show_continue(n.state() == &NodeState::Synced);
    b.set_first_run_line(n.first_run_line().unwrap_or_default().into());
    let rows: Vec<SharedString> = n
        .remembered_rows()
        .iter()
        .map(|p| p.display().to_string().into())
        .collect();
    b.set_remembered(ModelRc::new(VecModel::from(rows)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_offers_a_window_for_every_other_network() {
        let labels = |network, mainnet| -> Vec<&str> {
            other_networks(network, mainnet)
                .into_iter()
                .map(Network::label)
                .collect()
        };
        assert_eq!(labels(Network::signet(), false), ["Testnet4"]);
        assert_eq!(labels(Network::testnet4(), false), ["Signet"]);
        assert_eq!(labels(Network::mainnet(), true), ["Signet", "Testnet4"]);
        assert_eq!(labels(Network::signet(), true), ["Mainnet", "Testnet4"]);
        assert_eq!(labels(Network::testnet4(), true), ["Mainnet", "Signet"]);
    }

    #[test]
    fn a_mainnet_window_has_no_band() {
        assert_eq!(band(Network::mainnet()), "");
        assert_eq!(band(Network::signet()), "Signet");
        assert_eq!(band(Network::testnet4()), "Testnet4");
    }
}
