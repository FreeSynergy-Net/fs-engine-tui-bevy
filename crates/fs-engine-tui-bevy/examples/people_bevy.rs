//! The people window of the terminal engine inside a Bevy app, all SAMPLE DATA: the same scene as `people_tui` of `fs-engine-tui` (a table of
//! people with a marked selection, sort keys 1 2 3 and 0, scroll, a detail page), but the loop is Bevy's (`bevy_ratatui` terminal plugins, a
//! schedule runner at 30 frames a second). It is a terminal, not a Bevy window. Leave with `ctrl-c`.
//!
//! Pattern: Fixture (a `WindowHost` over the model of `people/scene.rs`), installed with `fs_engine_tui_bevy::install`.

#[path = "people/scene.rs"]
mod scene;

use std::sync::Arc;
use std::time::Duration;

use bevy::app::ScheduleRunnerPlugin;
use bevy::prelude::{App, MinimalPlugins, PluginGroup};
use bevy_ratatui::TerminalPlugins;
use fs_core_engine::{
    ConnectionAudience, DrawTarget, EngineDraw, Extent, Presenting, RawInput, SceneRefusal,
    TokenSet, WindowHost,
};
use fs_engine_tui::{ColourDepth, Palette, TuiEngine};

const THEME: [(&str, &str); 15] = [
    ("page", "#f7f8fb"),
    ("surface", "#ffffff"),
    ("bar", "#eceef4"),
    ("line", "#c9cdd8"),
    ("ink", "#1d2230"),
    ("ink-dim", "#5d6475"),
    ("accent", "#dbe6ff"),
    ("accent-ink", "#12326e"),
    ("problem", "#fde4e1"),
    ("problem-ink", "#7a1410"),
    ("title", "#dfe3ee"),
    ("space-small", "4px"),
    ("space", "8px"),
    ("space-large", "12px"),
    ("radius", "4px"),
];

struct Window {
    engine: Arc<TuiEngine>,
    people: scene::People,
}

impl Window {
    fn draw(&self) -> Result<(), SceneRefusal> {
        let scene = self.people.scene();
        let checked = scene.check_for(ConnectionAudience::Compositor)?;
        self.engine.draw(DrawTarget(1), checked).map(|_| ())
    }
}

impl WindowHost for Window {
    fn open(&mut self) -> Result<(), SceneRefusal> {
        self.draw()
    }

    fn redraw(&mut self) -> Result<Presenting, SceneRefusal> {
        self.draw()?;
        Ok(Presenting::Keep)
    }

    fn resized(&mut self, _target: DrawTarget, extent: Extent) -> bool {
        self.people.columns = extent.width();
        self.people.rows = extent.height();
        true
    }

    fn input(&mut self, _target: DrawTarget, raw: RawInput) -> bool {
        self.people.apply(&raw.gesture, scene::People::row_at)
    }
}

fn main() {
    let tokens = TokenSet::from_pairs(THEME).expect("the theme");
    let palette =
        Palette::from_tokens("default", &tokens, ColourDepth::TrueColour).expect("a palette");
    let engine = Arc::new(TuiEngine::new(palette));
    let window = Window {
        engine: Arc::clone(&engine),
        people: scene::People::new(),
    };
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins.set(ScheduleRunnerPlugin::run_loop(Duration::from_millis(33))),
        TerminalPlugins,
    ));
    fs_engine_tui_bevy::install(&mut app, engine, window);
    app.run();
}
