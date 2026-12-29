//! The host resource and the installer: what a Bevy app needs to show windows of the terminal engine.
//!
//! Pattern: Adapter + Resource – the compositor's `WindowHost` and the engine live in ONE non-send resource of the app; the systems of this
//! crate are the only code that touches it.

use std::sync::Arc;

use bevy::prelude::{App, PreUpdate, Startup, Update};
use fs_core_engine::{DrawTarget, ResizeLatest, SizeUnit, WindowHost};
use fs_engine_tui::TuiEngine;

use crate::systems::{feed_input, open_host, present};

/// The window host and the engine of the app (a non-send resource: a host is not required to be `Send`).
pub struct TuiHost {
    pub(crate) engine: Arc<TuiEngine>,
    pub(crate) host: Box<dyn WindowHost>,
    pub(crate) target: Option<DrawTarget>,
    pub(crate) resizes: ResizeLatest,
}

impl TuiHost {
    /// The host over `engine`.
    #[must_use]
    pub fn new(engine: Arc<TuiEngine>, host: impl WindowHost) -> Self {
        Self {
            engine,
            host: Box::new(host),
            target: None,
            resizes: ResizeLatest::new(SizeUnit::Cells),
        }
    }
}

/// Puts `host` and `engine` into `app`: the host is opened at the start, the input of the terminal reaches it before each update, and each
/// update asks it to redraw and shows the engine's buffer. The app needs `bevy_ratatui`'s `TerminalPlugins` (the terminal and its messages)
/// and a runner (for example `ScheduleRunnerPlugin::run_loop`).
pub fn install(app: &mut App, engine: Arc<TuiEngine>, host: impl WindowHost) {
    app.insert_non_send(TuiHost::new(engine, host))
        .add_systems(Startup, open_host)
        .add_systems(PreUpdate, feed_input)
        .add_systems(Update, present);
}
