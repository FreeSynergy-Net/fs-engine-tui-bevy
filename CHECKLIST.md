# Checklist

1. [ ] 30.12. A run on a real terminal (a pty row like the one of `fs-engine-tui`: the app draws a scene, takes a key, survives a resize, ends on `Close`, the terminal is put back): today only the input systems are exercised, `present` is not (it needs a terminal).
2. [ ] 30.12. The exit codes tell the failure now (2 host open, 3 host redraw, 4 terminal draw); still open: print the refusal code of the host to the standard error after the terminal is restored (the engine has no one place for it yet; the alternate screen would swallow a line written during the run).
3. [ ] 30.12. Pin `fs-engine-tui`, `fs-core-engine` and `fs-core-characters` by the index when they are released (today by sha in `.fs/ci-patch.toml`); `bevy` and `bevy_ratatui` stay foreign crates at their released versions; follow upstream in the short rhythm.
4. [ ] 30.12. The prompt and the other trusted surfaces: the engine draws them into its buffer, so they show here too; a row with a prompt scene once there is a terminal row.
5. [ ] 30.12. `window-demo/` is not built by CI, so it can rot: replace it by the window binary crate of the engine (the per-engine window process of the compositor ruling), which CI builds with the Wayland libraries, then delete the demo.
