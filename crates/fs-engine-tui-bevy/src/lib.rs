//! Pattern: Adapter – the terminal engine `fs-engine-tui` (ratatui over crossterm, unchanged) hosted inside a Bevy app through `bevy_ratatui`.
//!
//! The engine draws a scene into a cell buffer and takes the input of the terminal; Bevy owns the loop. [`install`] puts a window host (the
//! compositor's `WindowHost`) and the engine into an app: one system opens the host, one reads the key, mouse and resize messages of
//! `bevy_ratatui` and hands them to the host (the resize once per frame, as one extent in cells), one asks the host to redraw and shows the
//! buffer of the engine on the terminal, and ends the app when the host says `Close`. No Bevy type reaches the engine or the contract.
//!
//! Not here: a Bevy window or renderer (a terminal only), styling of the chrome (the engine paints from the theme tokens), a 3d scene.
//!
//! The crate depends on `fs-engine-tui` and `fs-core-engine` among the FreeSynergy crates.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod host;
mod systems;
#[cfg(test)]
mod tests;

pub use host::{TuiHost, install};
pub use systems::{EXIT_HOST_OPEN, EXIT_HOST_REDRAW, EXIT_TERMINAL_DRAW};
