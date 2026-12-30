//! Rows of the input systems with a fake host: a key reaches the host as text, the mouse as a gesture, a resize is kept as the latest extent in
//! cells, and nothing reaches a host before the engine has drawn.
//!
//! Pattern: Fake host (records what it was given) – the systems run in a headless app without a terminal.

use std::sync::{Arc, Mutex};

use bevy::prelude::{App, AppExit, Update};
use bevy_ratatui::crossterm::event::KeyEventKind;
use bevy_ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use bevy_ratatui::event::{KeyMessage, MouseMessage, ResizeMessage};
use fs_core_engine::{
    DrawTarget, Gesture, Presenting, RawInput, SceneCode, SceneRefusal, WindowHost, refuse,
};
use fs_engine_tui::{ColourDepth, Palette, TuiEngine};
use ratatui::layout::Size;

use crate::TuiHost;
use crate::systems::{EXIT_HOST_OPEN, EXIT_HOST_REDRAW, feed_input, open_host, redraw_host};

/// What the fake host was given.
#[derive(Default)]
struct Seen {
    inputs: Vec<RawInput>,
}

struct Fake(Arc<Mutex<Seen>>);

impl WindowHost for Fake {
    fn open(&mut self) -> Result<(), SceneRefusal> {
        Ok(())
    }

    fn redraw(&mut self) -> Result<Presenting, SceneRefusal> {
        Ok(Presenting::Keep)
    }

    fn input(&mut self, _target: DrawTarget, raw: RawInput) -> bool {
        self.0.lock().expect("a lock").inputs.push(raw);
        true
    }
}

fn engine() -> Arc<TuiEngine> {
    let tokens = fs_core_engine::TokenSet::from_pairs(fs_core_engine::Token::ALL.iter().map(|t| {
        (
            t.word(),
            if t.kind() == fs_core_engine::TokenKind::Length {
                "1px"
            } else {
                "#102030"
            },
        )
    }))
    .expect("tokens");
    let palette =
        Palette::from_tokens("default", &tokens, ColourDepth::TrueColour).expect("a palette");
    Arc::new(TuiEngine::new(palette))
}

fn app(drawn: bool) -> (App, Arc<Mutex<Seen>>) {
    let seen = Arc::new(Mutex::new(Seen::default()));
    let mut app = App::new();
    app.add_message::<KeyMessage>()
        .add_message::<MouseMessage>()
        .add_message::<ResizeMessage>();
    let mut host = TuiHost::new(engine(), Fake(Arc::clone(&seen)));
    if drawn {
        host.target = Some(DrawTarget(1));
    }
    app.insert_non_send(host).add_systems(Update, feed_input);
    (app, seen)
}

fn key(c: char) -> KeyMessage {
    KeyMessage(KeyEvent::new_with_kind(
        KeyCode::Char(c),
        KeyModifiers::NONE,
        KeyEventKind::Press,
    ))
}

#[test]
fn a_key_and_a_mouse_press_reach_the_host_as_gestures() {
    let (mut app, seen) = app(true);
    app.world_mut().write_message(key('a'));
    app.world_mut().write_message(MouseMessage(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: 3,
        row: 2,
        modifiers: KeyModifiers::NONE,
    }));
    app.update();
    let inputs = &seen.lock().expect("a lock").inputs;
    assert_eq!(inputs.len(), 2, "{inputs:?}");
    assert!(matches!(&inputs[0].gesture, Gesture::TextInput(text) if text.as_str() == "a"));
    assert_eq!(inputs[1].position.map(|p| (p.x, p.y)), Some((3, 2)));
}

#[test]
fn nothing_reaches_the_host_before_the_engine_has_drawn() {
    let (mut app, seen) = app(false);
    app.world_mut().write_message(key('a'));
    app.update();
    assert_eq!(seen.lock().expect("a lock").inputs.len(), 0);
}

#[test]
fn many_resizes_leave_one_extent_in_cells_with_the_latest_size() {
    let (mut app, _seen) = app(true);
    for width in 40..140u16 {
        app.world_mut()
            .write_message(ResizeMessage(Size::new(width, 30)));
    }
    app.update();
    let mut host = app.world_mut().non_send_mut::<TuiHost>();
    let taken = host.resizes.take().expect("one size");
    assert_eq!((taken.extent.width(), taken.extent.height()), (139, 30));
    assert!(host.resizes.take().is_none(), "one layout, not a hundred");
}

/// A host that cannot open its windows.
struct Refusing {
    open: bool,
}

impl WindowHost for Refusing {
    fn open(&mut self) -> Result<(), SceneRefusal> {
        if self.open {
            Err(refuse(SceneCode::NameBad))
        } else {
            Ok(())
        }
    }

    fn redraw(&mut self) -> Result<Presenting, SceneRefusal> {
        Err(refuse(SceneCode::NameBad))
    }

    fn input(&mut self, _target: DrawTarget, _raw: RawInput) -> bool {
        false
    }
}

#[test]
fn a_host_that_cannot_open_ends_the_app_with_its_own_exit_code() {
    let mut app = App::new();
    app.insert_non_send(TuiHost::new(engine(), Refusing { open: true }))
        .add_systems(Update, open_host);
    app.update();
    assert_eq!(app.should_exit(), Some(AppExit::from_code(EXIT_HOST_OPEN)));
}

#[test]
fn a_host_that_refuses_a_redraw_ends_the_app_with_its_own_exit_code() {
    let mut host = TuiHost::new(engine(), Refusing { open: false });
    assert_eq!(
        redraw_host(&mut host),
        Some(AppExit::from_code(EXIT_HOST_REDRAW))
    );
}

#[test]
fn a_host_that_keeps_its_windows_does_not_end_the_app() {
    let (mut app, _seen) = app(true);
    let mut host = app.world_mut().non_send_mut::<TuiHost>();
    assert_eq!(redraw_host(&mut host), None);
}
