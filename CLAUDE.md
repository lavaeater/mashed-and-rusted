# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

Working rules (scope, checks to run, asset and balance constraints) are in AGENTS.md; the game spec, controls and balance baseline are in README.md.

@AGENTS.md

## Commands

```sh
cargo run                                   # lobby; add --highline for the second circuit
cargo run -- --demo --seed 15               # four bots, replays a balance-sweep seed
cargo run -- --demo --shot 5 race.png       # screenshot after 5 game seconds, then exit
cargo test --workspace
cargo test -p mashed-and-rusted bots_finish_a_match     # one test, by name
cargo fmt -p mashed-and-rusted -p jolt-planar -- --check
cargo run --manifest-path crates/playtest/Cargo.toml -- 100   # seeds 1-100 on both tracks
```

`crates/playtest` is its own workspace with its own lockfile and target directory, so `--workspace` does not build it. It compiles `src/race` and `src/track.rs` directly through `#[path]`: those files must not depend on rendering, audio, UI or anything else in `main.rs`.

### Sibling checkouts

`../lava_ui_builder` is required to build the game. `../aliens-vs-suburbia/vendor/bevy_playtest` is required only by `crates/playtest`.

### Build cache

kache is the rustc wrapper, set in the user's `~/.cargo/config.toml`, not in this repo. The Bevy feature list and the profiles in Cargo.toml mirror `../aliens-vs-suburbia`. Changing features, `opt-level` or `debug` changes the cache keys and recompiles the affected dependencies. `kache stats` shows the hit rate and `kache explain` shows why crates missed.

## Architecture

**`Race` (`src/race/mod.rs`) is the whole simulation.** It is one Bevy resource that owns the phase, drivers, scores, pickups, projectiles and a private Jolt world; cars are not entities. `Race::tick([Option<Controls>; 4])` advances one 60 Hz step, and `None` for a seat means its bot drives. Tests and the playtest runner call `tick` directly without an app. `src/race/combat.rs` is a second `impl Race` for weapons, pickups and helicopters.

The phases run Lobby → Countdown → Racing → Result → Countdown (next round, regridded where the winner finished) or Winner. `eliminate` turns a driver `out`, which makes that seat a helicopter and releases a tumbling wreck body.

**Data flow per frame** (`src/main.rs`): `lobby` (PreUpdate) maps devices to `Seats` and handles menus; `drive` (FixedUpdate) turns `Seats` into `Controls` and calls `tick`; `view`, `ui` and `sound` (Update) read `Race`. The simulation talks back through fields that presentation drains or draws: `sounds` and `beep` are taken by the audio systems, `effects` and `shake` are read by the view. `finish_speed` slows `Time<Virtual>` for the finish, which slows the fixed steps too.

**Coordinates.** Simulation is 2D: `Vec2` is world XZ, and heading 0 faces -Z, positive clockwise. Height is derived (`Driver::height`: road elevation plus scripted jump and blast arcs), not simulated. Jolt (`crates/jolt-planar`) only integrates planar translation and resolves car contacts: each tick writes `Motion` in, steps, then reads position and velocity back. Heading, grip and drift are arcade code in `Driver::drive`. Wrecks are the exception, with full six-degree bodies.

**Track** (`src/track.rs`) builds a closed Catmull-Rom centreline from `assets/tracks/*.track` (embedded with `include_str!`), 24 samples per row. `project(pos, previous)` returns continuous progress across laps plus the distance from the centreline; pass the driver's last progress as `previous`. Surfaces are fractions of the lap length and shared by both circuits. Highline's shortcut, ramp, bridge stripes and tunnel are hard-coded sample indices in `track.rs` and `view/course.rs`, so adding or removing track rows moves them.

**View** (`src/view/`) spawns a fixed pool of `Actor` entities once and updates or hides them from `Race` each frame. Both circuits are spawned at startup under `Actor::Circuit(high)`, and switching tracks toggles visibility.

Per-car data is index-based and spread over several files: names, acceleration, top speed, grip and mass in `race/mod.rs`, `PAINT` and model names in `view/mod.rs`. `shots_fired` and `hits` are indexed by weapon order, with the helicopter at 5.
