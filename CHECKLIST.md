# Checklist

1. [ ] 30.12. A run on a real terminal (a pty row like the one of `fs-engine-tui`: the app draws a scene, takes a key, survives a resize, ends on `Close`, the terminal is put back): today only the input systems are exercised, `present` is not (it needs a terminal).
2. [ ] 30.12. A failure of the host or of the terminal ends the app with `AppExit::error()` without a word; carry the refusal code to the standard error when the engine has one place for it.
3. [ ] 30.12. Pin `fs-engine-tui`, `fs-core-engine` and `fs-core-characters` by the index when they are released (today by sha in `.fs/ci-patch.toml`); `bevy` and `bevy_ratatui` stay foreign crates at their released versions; follow upstream in the short rhythm.
4. [ ] 30.12. The prompt and the other trusted surfaces: the engine draws them into its buffer, so they show here too; a row with a prompt scene once there is a terminal row.
