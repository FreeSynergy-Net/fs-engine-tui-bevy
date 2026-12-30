# fs-engine-tui-bevy

The terminal engine `fs-engine-tui` (ratatui over crossterm, unchanged) hosted inside a Bevy app through `bevy_ratatui` 0.14: the variant WITH Bevy support. The base engine stays free of Bevy (its own repository holds no Bevy in its lock); this crate is the only place where the two meet.

`install(app, engine, host)` puts the compositor's `WindowHost` and the engine into an app that has `bevy_ratatui`'s `TerminalPlugins` and a runner: the host is opened at the start, the key, mouse and resize messages of the terminal reach it before each update (a resize as ONE extent in cells per frame), and each update asks it to redraw and shows the buffer of the engine on the terminal; the app ends when the host closes. No Bevy window, no renderer, no Bevy type in the engine or the contract. Foreign crates are used as they are.

Written with AI help (Claude Sonnet 5.5).

## The window demo (not built by CI)

`window-demo/` shows the people window of the terminal engine in a Bevy window instead of the terminal. It sits outside the workspace (`exclude`), because the window backend needs the Wayland system libraries that the CI runners do not have, so CI does not build it and it can rot. Run it in your own desktop session:

`cargo run --manifest-path window-demo/Cargo.toml --example people_bevy_window`

It is a stand-in without logic of its own; the window binary crate of the engine replaces it and the demo is then deleted (CHECKLIST).
