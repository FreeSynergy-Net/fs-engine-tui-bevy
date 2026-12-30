# Changelog

Version = tag.

## 0.1.0

- **Added (AI-written, Claude Sonnet 5.5): the example `people_bevy` (the people window of the terminal engine inside a Bevy app) and `window-demo/`** (the same window in a Bevy window; a stand-in outside the workspace, not built by CI because its backend needs the Wayland system libraries; no logic of the library lives there).

- **Added (AI-written, Claude Sonnet 5.5): the exit codes `EXIT_HOST_OPEN` (2), `EXIT_HOST_REDRAW` (3), `EXIT_TERMINAL_DRAW` (4)** as public constants. Rows: a host that cannot open ends the app with 2, a host that refuses a redraw with 3 (the redraw step is `redraw_host`), a host that keeps its windows does not end it; code 4 needs a real terminal (card).
- **Changed (AI-written, Claude Sonnet 5.5): a failure ends the app with its own exit code** instead of one anonymous `AppExit::error()`.

- **Added (AI-written, Claude Sonnet 5.5): the terminal engine as a Bevy app part.** `install(app, engine, host)` and the resource `TuiHost`: the systems open the host, feed it the key, mouse and resize messages of `bevy_ratatui` (the resize as one extent in cells per frame, latest wins), present the buffer of the engine through `RatatuiContext` and end the app when the host closes or fails. Rows with a fake host in a headless app: a key and a mouse press reach the host, nothing reaches it before the engine has drawn, a hundred resizes are one extent with the latest size.
