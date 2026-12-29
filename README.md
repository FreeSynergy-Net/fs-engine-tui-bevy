# fs-engine-tui-bevy

The terminal engine `fs-engine-tui` (ratatui over crossterm, unchanged) hosted inside a Bevy app through `bevy_ratatui` 0.14: the variant WITH Bevy support. The base engine stays free of Bevy (its own repository holds no Bevy in its lock); this crate is the only place where the two meet.

`install(app, engine, host)` puts the compositor's `WindowHost` and the engine into an app that has `bevy_ratatui`'s `TerminalPlugins` and a runner: the host is opened at the start, the key, mouse and resize messages of the terminal reach it before each update (a resize as ONE extent in cells per frame), and each update asks it to redraw and shows the buffer of the engine on the terminal; the app ends when the host closes. No Bevy window, no renderer, no Bevy type in the engine or the contract. Foreign crates are used as they are.

Written with AI help (Claude Sonnet 5.5).
