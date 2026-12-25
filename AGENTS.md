# Mashed And Rusted

## Codex Notes

- Read the game spec in README.md. Keep the circuits, presentation and balance original. Use the supplied Kenney assets and retain the licence files.
- The first track, Breakwater, mixes three surfaces. Use the same centreline for rendering, bots, pickups, progress and the drop-off. Keep progress continuous across the start line.
- Use Bevy 0.20.1 and the sibling lava_ui_builder checkout. Race input is local. Keyboard layouts and controllers occupy distinct seats, with bots in unclaimed seats.
- Keep gameplay in fixed steps, independent of rendering and audio. Keep Jolt details inside crates/jolt-planar. The reference for the eventual shared Bevy integration is ../aliens-vs-suburbia/src/physics/jolt. Its adapter wraps oxijolt and has a much wider scope than the racing game.
- The Kenney Racing Kit GLBs have an offset root and the cars face local +Z. Apply the visual correction below the gameplay transform.
- Run `cargo fmt -p mashed-and-rusted -p jolt-planar -- --check` and `cargo test --workspace` after changes. Smoke-test the window with `cargo run` for input, asset or UI changes.
- For visual checks use `cargo run -- --shot 2 /tmp/grid.png` and `cargo run -- --demo --shot 5 /tmp/race.png`. The timer uses game time. Keep the four cars visible in the lobby and match the HUD colours to the GLB materials.
- The first balance pass uses a 32 m gap, first to five and two rows of four boxes. Playtest corner exits on ice, how easy it is to escape helicopter fire and how readable the gap is during contact.
- Scope formatting to the two workspace packages. Cargo's `fmt --all` also traverses the separate Lava UI checkout.
- Check both circuits with the isolated bevy_playtest runner in crates/playtest. Use the same seeds before and after balance changes. Keep the one-second mine fuse and other rules in the spec consistent for humans and bots.
