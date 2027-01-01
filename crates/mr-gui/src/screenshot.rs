//! Headless rendering through Slint's software renderer (addendum G-18): the
//! spike's `--screenshot DIR SCALE` mode, now the screenshot harness. Also the
//! headless platform the layout tests read real geometry from (G-19).
#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::rc::Rc;

use refugium_view::fixtures;
use refugium_view::network::Network;
use refugium_view::route::Route;
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter, WindowEvent};
use slint::{ComponentHandle, PhysicalSize, PlatformError, Rgb8Pixel};

use crate::shell::{self, SharedView};
use crate::ui::{AppWindow, MessageWindow};

struct Headless {
    window: Rc<MinimalSoftwareWindow>,
}

thread_local! {
    /// The headless platform's own clock: it moves only when [`capture`]
    /// moves it, so a screenshot shows every motion at its end state
    /// (design rules E10) and not at a moment of the wall clock.
    static CLOCK: std::cell::Cell<std::time::Duration> = const { std::cell::Cell::new(std::time::Duration::ZERO) };
}

impl Platform for Headless {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        Ok(self.window.clone())
    }

    fn duration_since_start(&self) -> std::time::Duration {
        CLOCK.with(std::cell::Cell::get)
    }
}

/// Install the headless software platform on this thread and return its one
/// window. Every component shown on this thread draws into it.
pub fn headless_window() -> Result<Rc<MinimalSoftwareWindow>, PlatformError> {
    let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Headless {
        window: window.clone(),
    }))
    .map_err(|e| PlatformError::Other(format!("{e}")))?;
    Ok(window)
}

/// A rendered frame.
pub struct Frame {
    /// Width in physical pixels.
    pub width: u32,
    /// Height in physical pixels.
    pub height: u32,
    /// RGB bytes, row-major.
    pub rgb: Vec<u8>,
}

/// Lay out and draw the window at a logical size and scale.
pub fn capture(window: &MinimalSoftwareWindow, logical: (u32, u32), scale: f32) -> Frame {
    // Rounded, never truncated: 1440 * 1.5 is exact, but scales are floats.
    let w = (logical.0 as f32 * scale).round() as u32;
    let h = (logical.1 as f32 * scale).round() as u32;
    window.dispatch_event(WindowEvent::ScaleFactorChanged {
        scale_factor: scale,
    });
    window.set_size(PhysicalSize::new(w, h));
    slint::platform::update_timers_and_animations();
    let mut buf = vec![Rgb8Pixel::new(0, 0, 0); (w as usize) * (h as usize)];
    // A first draw starts every animation the screen has (a Slint animation
    // starts at its first read); a second, two seconds later on this platform's
    // clock (past the start screen's 1350 ms arrival, M6), is the settled screen
    // the golden shows.
    window.request_redraw();
    window.draw_if_needed(|r| {
        r.render(&mut buf, w as usize);
    });
    CLOCK.with(|c| c.set(c.get() + std::time::Duration::from_secs(2)));
    slint::platform::update_timers_and_animations();
    window.request_redraw();
    window.draw_if_needed(|r| {
        r.render(&mut buf, w as usize);
    });
    Frame {
        width: w,
        height: h,
        rgb: buf.iter().flat_map(|p| [p.r, p.g, p.b]).collect(),
    }
}

/// Encode a frame as PNG.
pub fn write_png(frame: &Frame, out: &Path) -> std::io::Result<()> {
    let file = std::fs::File::create(out)?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), frame.width, frame.height);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    // Goldens at three scales are committed (G-18): the smallest files png
    // makes (High also selects the adaptive row filter).
    enc.set_compression(png::Compression::High);
    let mut wr = enc.write_header().map_err(std::io::Error::other)?;
    wr.write_image_data(&frame.rgb)
        .map_err(std::io::Error::other)?;
    wr.finish().map_err(std::io::Error::other)
}

/// The wide window (the mockup's size) and the narrow one, where the sidebar
/// stacks above the content (UI §6).
pub const WIDE: (u32, u32) = (1440, 1080);
/// See [`WIDE`].
pub const NARROW: (u32, u32) = (720, 1080);

/// One shell state to render.
pub struct Shot {
    /// File stem.
    pub name: &'static str,
    /// Logical size.
    pub size: (u32, u32),
    /// Puts the shell in this state.
    pub set: fn(&SharedView, &AppWindow),
}

fn open(
    view: &SharedView,
    app: &AppWindow,
    network_pick: fn(Network) -> bool,
    chain: Option<&str>,
    route: Route,
) {
    let index =
        view.borrow().profiles().iter().position(|p| {
            network_pick(p.network()) && (chain.is_none() || p.chain_label() == chain)
        });
    if let Some(i) = index {
        let ok = view.borrow_mut().select_profile(i).is_ok()
            && view.borrow_mut().navigate(route).is_ok();
        if ok {
            shell::refresh(app, &view.borrow());
        }
    }
}

/// Start with the three-panel intro open.
fn intro_shot(app: &AppWindow) {
    let b = app.global::<crate::ui::HelpBridge>();
    b.set_explainer_start(true);
    b.set_explainer_open(true);
}

/// Every shell state the harness renders. The dashboard's and the wizard's
/// shots are those screens' (their owners regenerate their goldens).
pub const SHOTS: &[Shot] = &[
    Shot {
        name: "shell-start",
        size: WIDE,
        set: |_, _| {},
    },
    Shot {
        name: "intro",
        size: WIDE,
        set: |_, a| intro_shot(a),
    },
    Shot {
        name: "intro-960",
        size: (960, 560),
        set: |_, a| intro_shot(a),
    },
    Shot {
        name: "shell-start-narrow",
        size: NARROW,
        set: |_, _| {},
    },
    Shot {
        name: "shell-open-from-plates",
        size: WIDE,
        set: |v, a| {
            if v.borrow_mut().navigate(Route::OpenFromPlates).is_ok() {
                shell::refresh(a, &v.borrow());
            }
        },
    },
    Shot {
        name: "shell-receive-signet",
        size: WIDE,
        set: |v, a| open(v, a, |n| n == Network::Signet, None, Route::Receive),
    },
    Shot {
        name: "shell-recovery-testnet3",
        size: WIDE,
        set: |v, a| {
            open(
                v,
                a,
                |n| n == Network::Testnet,
                Some("testnet3"),
                Route::RecoveryManual,
            )
        },
    },
    Shot {
        name: "shell-epochs-testnet4-narrow",
        size: NARROW,
        set: |v, a| {
            open(
                v,
                a,
                |n| n == Network::Testnet,
                Some("testnet4"),
                Route::Epochs,
            )
        },
    },
    Shot {
        name: "dashboard-overview-mainnet",
        size: WIDE,
        set: |v, a| open(v, a, |n| n == Network::Mainnet, None, Route::Overview),
    },
    Shot {
        name: "wizard-create-mainnet",
        size: WIDE,
        set: |v, a| open(v, a, |n| n == Network::Mainnet, None, Route::CreateWizard),
    },
];

/// The harness's node: a ScriptedCore that answers no call (plan lane D23,
/// "Test seams"). A release build has no ScriptedCore (it is compiled only
/// with debug assertions), so there the harness gets a Core that answers no
/// call either; the harness runs no job, so neither is ever asked.
pub fn no_node() -> crate::node_screen::NodeFactory {
    #[cfg(debug_assertions)]
    {
        Box::new(refugium_node::fake::ScriptedCore::new().factory())
    }
    #[cfg(not(debug_assertions))]
    {
        Box::new(|_| Box::new(NoCalls))
    }
}

/// A Core that sends nothing: no cookie, and no reply to any call.
#[cfg(not(debug_assertions))]
struct NoCalls;

#[cfg(not(debug_assertions))]
impl refugium_node::core::Core for NoCalls {
    fn read_cookie(
        &mut self,
    ) -> Result<refugium_node::cookie::Cookie, refugium_node::core::Failure> {
        Err(refugium_node::core::Failure::CookieMissing)
    }
    fn call(
        &mut self,
        _: Option<&str>,
        _: refugium_node::core::Method,
        _: Vec<refugium_node::core::Value>,
    ) -> refugium_node::core::CallResult {
        Err(refugium_node::core::Failure::NoReply)
    }
    fn call_named(
        &mut self,
        _: Option<&str>,
        _: refugium_node::core::Method,
        _: refugium_node::core::Map<String, refugium_node::core::Value>,
    ) -> refugium_node::core::CallResult {
        Err(refugium_node::core::Failure::NoReply)
    }
    fn check_cookie(&mut self) -> Result<(), refugium_node::core::Failure> {
        Err(refugium_node::core::Failure::CookieMissing)
    }
}

/// Render every shot and the message window at one scale. Installs the headless
/// platform on this thread, so call it once per thread.
pub fn render_all(scale: f32) -> Result<Vec<(String, Frame)>, PlatformError> {
    render_all_with(scale, |_, _| {})
}

/// [`render_all`], calling `inspect` with each shot's name and window right
/// after it is drawn, while it is still shown (G-18's font check reads the
/// rendered tree there).
pub fn render_all_with(
    scale: f32,
    mut inspect: impl FnMut(&str, &slint::Window),
) -> Result<Vec<(String, Frame)>, PlatformError> {
    crate::grid_round::set_settings_dir(None);
    let window = headless_window()?;
    let mut frames = Vec::new();
    // The dashboard's and the wizard's own states follow the shell's (plans U2, U3).
    for shot in SHOTS
        .iter()
        .chain(crate::dashboard::SHOTS)
        .chain(crate::wizard::SHOTS)
    {
        let app = AppWindow::new()?;
        let view = shell::install(
            &app,
            fixtures::profiles(),
            no_node(),
            std::rc::Rc::new(crate::clock::InstantClock::new()),
        );
        // The pictures are the same whether this program offers mainnet or not.
        crate::node_screen::set_network_texts(
            &app.global::<crate::ui::NodeBridge>(),
            refugium_node::node::Network::signet(),
            false,
        );
        (shot.set)(&view, &app);
        app.show()?;
        frames.push((shot.name.to_owned(), capture(&window, shot.size, scale)));
        inspect(shot.name, app.window());
        app.hide()?;
    }
    let msg = MessageWindow::new()?;
    msg.set_message(
        refugium_view::texts::crash_message(
            crate::launcher::VERSION,
            Some("crates/mr-gui/src/child.rs:1"),
            true,
        )
        .into(),
    );
    msg.show()?;
    frames.push((
        "message-crash".to_owned(),
        capture(&window, (560, 260), scale),
    ));
    inspect("message-crash", msg.window());
    msg.hide()?;
    Ok(frames)
}

/// `mr-gui --screenshot DIR SCALE`: write every shot as `<name>@<scale>x.png`.
pub fn run(dir: &Path, scale: f32) -> Result<Vec<PathBuf>, Box<dyn std::error::Error>> {
    std::fs::create_dir_all(dir)?;
    let mut written = Vec::new();
    for (name, frame) in render_all(scale)? {
        let out = dir.join(format!("{name}@{scale}x.png"));
        write_png(&frame, &out)?;
        written.push(out);
    }
    Ok(written)
}
