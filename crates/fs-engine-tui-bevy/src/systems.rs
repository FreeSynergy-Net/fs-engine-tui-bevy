//! The three systems: open the host, feed the input, present the frame.
//!
//! Pattern: Pipes and Filters (terminal messages -> engine input -> host -> buffer -> terminal); no state of its own, everything is in `TuiHost`.

use bevy::prelude::{AppExit, MessageReader, MessageWriter, NonSendMut};
use bevy_ratatui::RatatuiContext;
use bevy_ratatui::event::{KeyMessage, MouseMessage, ResizeMessage};
use fs_core_engine::{Extent, Presenting, SizeUnit};
use fs_engine_tui::{key_input, mouse_input};

use crate::TuiHost;

/// Exit code when the host could not open its windows.
pub const EXIT_HOST_OPEN: u8 = 2;
/// Exit code when the host refused a redraw.
pub const EXIT_HOST_REDRAW: u8 = 3;
/// Exit code when the terminal could not show the frame.
pub const EXIT_TERMINAL_DRAW: u8 = 4;

/// Opens the host once (it draws each window once, so its target is known to the engine).
pub(crate) fn open_host(mut host: NonSendMut<TuiHost>, mut exit: MessageWriter<AppExit>) {
    if host.host.open().is_err() {
        exit.write(AppExit::from_code(EXIT_HOST_OPEN));
    }
}

/// Hands the key and mouse messages to the host and keeps the latest size.
pub(crate) fn feed_input(
    mut host: NonSendMut<TuiHost>,
    mut keys: MessageReader<KeyMessage>,
    mut mice: MessageReader<MouseMessage>,
    mut sizes: MessageReader<ResizeMessage>,
) {
    let host = &mut *host;
    host.target = host.engine.latest().or(host.target);
    for size in sizes.read() {
        let extent = Extent::new(
            SizeUnit::Cells,
            u32::from(size.width),
            u32::from(size.height),
        );
        // a size in the unit of the engine is never refused
        let _ = host.resizes.push(extent);
    }
    let Some(target) = host.target else {
        // nothing is drawn yet: nobody could have been pointed at
        keys.clear();
        mice.clear();
        return;
    };
    for key in keys.read() {
        if let Some(raw) = key_input(key.0) {
            host.host.input(target, raw);
        }
    }
    for mouse in mice.read() {
        if let Some(raw) = mouse_input(mouse.0) {
            host.host.input(target, raw);
        }
    }
}

/// Hands the latest size to the host once and asks it to redraw; the exit the host ends the app with (closed: success, refused: its own code), if any.
pub(crate) fn redraw_host(host: &mut TuiHost) -> Option<AppExit> {
    if let (Some(target), Some(taken)) = (host.target, host.resizes.take()) {
        host.host.resized(target, taken.extent);
    }
    match host.host.redraw() {
        Ok(Presenting::Keep) => None,
        Ok(Presenting::Close) => Some(AppExit::Success),
        Err(_) => Some(AppExit::from_code(EXIT_HOST_REDRAW)),
    }
}

/// Hands the latest size to the host once, asks it to redraw, shows the buffer of the engine, and ends the app when the host closes.
pub(crate) fn present(
    mut host: NonSendMut<TuiHost>,
    mut context: RatatuiContext,
    mut exit: MessageWriter<AppExit>,
) {
    let host = &mut *host;
    if let Some(done) = redraw_host(host) {
        exit.write(done);
        return;
    }
    host.target = host.engine.latest().or(host.target);
    if let Some(buffer) = host.target.and_then(|target| host.engine.buffer(target))
        && context
            .draw(|frame| frame.buffer_mut().merge(&buffer))
            .is_err()
    {
        exit.write(AppExit::from_code(EXIT_TERMINAL_DRAW));
    }
}
