//! The app's config folder: its settings and where Bitcoin Core's cookie files are. Nothing about a
//! Refugium is written there (SPEC_no_trace).

use std::path::PathBuf;

/// The variables [`config_dir`] reads, so tests can give their own.
#[derive(Clone, Debug, Default)]
pub struct ConfigEnv {
    /// `XDG_CONFIG_HOME`.
    pub xdg_config_home: Option<String>,
    /// `HOME`.
    pub home: Option<String>,
    /// `APPDATA` (Windows).
    pub appdata: Option<String>,
}

impl ConfigEnv {
    /// This process's variables.
    pub fn from_process() -> Self {
        let var = |k| std::env::var(k).ok().filter(|v: &String| !v.is_empty());
        ConfigEnv {
            xdg_config_home: var("XDG_CONFIG_HOME"),
            home: var("HOME"),
            appdata: var("APPDATA"),
        }
    }
}

/// Which OS's config folder rule applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfigOs {
    /// Linux and other Unix.
    Unix,
    /// macOS.
    MacOs,
    /// Windows.
    Windows,
}

impl ConfigOs {
    /// The OS this build runs on.
    pub fn this() -> Self {
        if cfg!(target_os = "windows") {
            ConfigOs::Windows
        } else if cfg!(target_os = "macos") {
            ConfigOs::MacOs
        } else {
            ConfigOs::Unix
        }
    }
}

/// Refugium's config folder (UI §4.2.1 "Remembered cookie files", R-5). `None` when the variable it needs is
/// unset.
pub fn config_dir(os: ConfigOs, env: &ConfigEnv) -> Option<PathBuf> {
    let dir = match os {
        ConfigOs::Unix => match &env.xdg_config_home {
            Some(x) => PathBuf::from(x).join("refugium"),
            None => PathBuf::from(env.home.as_ref()?)
                .join(".config")
                .join("refugium"),
        },
        ConfigOs::MacOs => PathBuf::from(env.home.as_ref()?)
            .join("Library")
            .join("Application Support")
            .join("Refugium"),
        ConfigOs::Windows => PathBuf::from(env.appdata.as_ref()?).join("Refugium"),
    };
    let network = refugium_node::node::Network::session();
    Some(if network == refugium_node::node::Network::signet() {
        dir
    } else {
        dir.join(network.chain())
    })
}
