//! The people window of the terminal engine in a BEVY WINDOW, all SAMPLE DATA: the same scene and keys as `people_bevy`, but the cell buffer of the
//! engine is shown by the window backend of `bevy_ratatui` (Bevy's window and renderer, the cells drawn as a texture) instead of a terminal.
//! Keys: arrows, page up/down, home/end, `1` `2` `3` sort, `0` no sort; the mouse is not mapped yet. `escape` leaves.
//!
//! Pattern: Fixture (a `WindowHost` that takes its gestures from a queue the key system of Bevy fills).

#[path = "people/scene.rs"]
mod scene;

use std::sync::{Arc, Mutex};

use bevy::app::AppExit;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::{App, DefaultPlugins, MessageReader, MessageWriter, Res, Resource, Update};
use bevy_ratatui::WindowedPlugins;
use fs_core_engine::{
    ConnectionAudience, DisplayText, DrawTarget, EngineDraw, Gesture, KeyName, Presenting,
    SceneRefusal, TokenSet, WindowHost,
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

type Queue = Arc<Mutex<Vec<Gesture>>>;

#[derive(Resource, Clone)]
struct Keys(Queue);

struct Window {
    engine: Arc<TuiEngine>,
    people: scene::People,
    queue: Queue,
}

impl WindowHost for Window {
    fn open(&mut self) -> Result<(), SceneRefusal> {
        Ok(())
    }

    fn input(&mut self, _target: DrawTarget, _raw: fs_core_engine::RawInput) -> bool {
        false
    }

    fn redraw(&mut self) -> Result<Presenting, SceneRefusal> {
        let gestures: Vec<Gesture> = self
            .queue
            .lock()
            .map(|mut q| std::mem::take(&mut *q))
            .unwrap_or_default();
        for gesture in &gestures {
            self.people.apply(gesture, scene::People::row_at);
        }
        let scene = self.people.scene();
        let checked = scene.check_for(ConnectionAudience::Compositor)?;
        self.engine.draw(DrawTarget(1), checked).map(|_| ())?;
        Ok(Presenting::Keep)
    }
}

fn keys(
    mut events: MessageReader<KeyboardInput>,
    queue: Res<Keys>,
    mut exit: MessageWriter<AppExit>,
) {
    for event in events.read().filter(|e| e.state.is_pressed()) {
        let named = |word: &str| {
            KeyName::parse(word)
                .ok()
                .map(|key| Gesture::Key { key, repeat: false })
        };
        let gesture = match &event.logical_key {
            Key::Escape => {
                exit.write(AppExit::Success);
                None
            }
            Key::ArrowDown => named("arrow-down"),
            Key::ArrowUp => named("arrow-up"),
            Key::PageDown => named("page-down"),
            Key::PageUp => named("page-up"),
            Key::Home => named("home"),
            Key::End => named("end"),
            Key::Character(text) => DisplayText::new(text.as_str()).ok().map(Gesture::TextInput),
            _ => None,
        };
        if let (Some(gesture), Ok(mut q)) = (gesture, queue.0.lock()) {
            q.push(gesture);
        }
    }
}

fn main() {
    let tokens = TokenSet::from_pairs(THEME).expect("the theme");
    let palette =
        Palette::from_tokens("default", &tokens, ColourDepth::TrueColour).expect("a palette");
    let engine = Arc::new(TuiEngine::new(palette));
    let queue: Queue = Arc::new(Mutex::new(Vec::new()));
    // the window backend starts with a grid of 80 by 24 cells
    let mut people = scene::People::new();
    people.columns = 80;
    people.rows = 24;
    let window = Window {
        engine: Arc::clone(&engine),
        people,
        queue: Arc::clone(&queue),
    };
    let mut app = App::new();
    app.add_plugins((DefaultPlugins, WindowedPlugins))
        // the terminal messages the installed systems read exist only with the terminal plugins: here nothing writes them
        .add_message::<bevy_ratatui::event::KeyMessage>()
        .add_message::<bevy_ratatui::event::MouseMessage>()
        .add_message::<bevy_ratatui::event::ResizeMessage>()
        .insert_resource(Keys(queue))
        .add_systems(Update, keys);
    fs_engine_tui_bevy::install(&mut app, engine, window);
    app.run();
}
