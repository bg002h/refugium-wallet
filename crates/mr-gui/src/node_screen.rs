//! The Node screen's controller (plan lane D23, D23-2; UI §4.2.1): binds
//! refugium-node's [`Node`] to `NodeBridge`. Every rule and text is
//! refugium-node's; this module converts and forwards, and runs each Connect
//! on a worker thread (addendum G-6), its result coming back on the UI
//! thread. It has no timer: a Connect runs only at the start-up try, the
//! Node screen's Connect and a Retry.
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc::{Receiver, Sender, channel};

use refugium_node::checks::{self, ConnectOutcome};
use refugium_node::cookie;
use refugium_node::core::Core;
use refugium_node::job::JobKind;
use refugium_node::node::{Network, Node, NodeState, NodeValues, SystemClock, Ticket};
use refugium_view::network::Network as ViewNetwork;
use refugium_view::route::Route;
use slint::ComponentHandle;

use crate::clock::MonotonicClock;
use crate::shell::{self, SharedView};
use crate::ui::{AppWindow, NodeBridge};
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
    tx: Sender<ConnectOutcome>,
    rx: Receiver<ConnectOutcome>,
    /// The round's local timers read it (D23-5, D23-6); no Connect does.
    #[allow(dead_code)]
    clock: Rc<dyn MonotonicClock>,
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

fn resolve_default() -> PathBuf {
    cookie::system_default_cookie_file()
}

/// Install the Node screen's controller on the window. Makes no call.
pub fn install(
    app: &AppWindow,
    view: &SharedView,
    factory: NodeFactory,
    clock: Rc<dyn MonotonicClock>,
) -> NodeHandle {
    let (tx, rx) = channel();
    let ctl: Shared = Rc::new(RefCell::new(NodeCtl {
        node: Node::new(Network::signet(), resolve_default()),
        factory,
        view: view.clone(),
        listeners: Vec::new(),
        pending: None,
        tx,
        rx,
        clock,
    }));
    let bridge = app.global::<NodeBridge>();
    bridge.set_band(ViewNetwork::Signet.name().into());

    let (c, w) = (ctl.clone(), app.as_weak());
    bridge.on_connect(move || {
        if let Some(app) = w.upgrade() {
            start(&c, &app, false);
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
        let resolve = resolve_default;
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
        (core, values, network, ctl.tx.clone())
    };
    notify(c, app);
    let weak = app.as_weak();
    let spawned = worker::spawn_blocking(
        move || {
            let out = checks::connect(core.as_mut(), &values, network, &SystemClock);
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
    {
        let mut guard = c.borrow_mut();
        let ctl = &mut *guard;
        while let Ok(out) = ctl.rx.try_recv() {
            if let Some(t) = ctl.pending.take() {
                open_node_screen |= ctl.node.finish_connect(t, out).open_node_screen;
            }
        }
    }
    if open_node_screen {
        let view = c.borrow().view.clone();
        let ok = view.borrow_mut().navigate(Route::Node).is_ok();
        if ok {
            shell::refresh(app, &view.borrow());
        }
    }
    notify(c, app);
}

/// Push the node's state into `NodeBridge`.
fn refresh(app: &AppWindow, ctl: &NodeCtl) {
    let n = &ctl.node;
    let b = app.global::<NodeBridge>();
    b.set_state_name(n.state().name().into());
    b.set_state_text(n.state().text().unwrap_or_default().into());
    b.set_show_retry(n.state().shows_retry());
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
}
