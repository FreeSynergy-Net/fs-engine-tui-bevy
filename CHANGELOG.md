# Changelog

Version = tag.

## 0.1.0

- **Added (AI-written, Claude Sonnet 5.5): the terminal engine as a Bevy app part.** `install(app, engine, host)` and the resource `TuiHost`: the systems open the host, feed it the key, mouse and resize messages of `bevy_ratatui` (the resize as one extent in cells per frame, latest wins), present the buffer of the engine through `RatatuiContext` and end the app when the host closes or fails. Rows with a fake host in a headless app: a key and a mouse press reach the host, nothing reaches it before the engine has drawn, a hundred resizes are one extent with the latest size.
