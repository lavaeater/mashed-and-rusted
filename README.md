# Mashed And Rusted

## Game Description

Mashed and Rushed is a re-imagining of the classic video game Mashed: Fully Loaded. Up to 4 players simultaneously race around a track trying to force each other off the track, pick up power ups and leave the others in the dust.

## Power Ups

In the regular game mode, once or twice per lap on a track there are power ups available to pick up, always in the form of four boxes on the track (so everyone can get a powerup).

### Machine Gun

The player gets a machine gun that automatically aims and shoots at the closest car in front that is also in a 30 degree cone in front of the car. Ammo lasts a few seconds and the hits does SOME damage, but mostly makes the hit car lose control.

### Mines

Player gets two mines they can drop on the track, they arm after 1 second. Next one to drive on them, including the player who dropped them, gets exploded. The explosion is survivable, the effect should be that the hit car flies in the air and flips around a bit.

### Barrel Bombs

Player gets two large barrel bombs. Dropping them shoots them high up in the air, and they then simply drop down on the track after them and its a big explosion.

### Heatseeker

OK, it's perhaps not a heat seeker. The player gets one or two missiles - the player then has to keep a car in front of them in a target until it is locked on (2-3 seconds), then they press FIRE to launch the missile, which accelerates but has worse turning than the cars. Boom. Could result in death but most likely that the player loses control of their car.

### Shotgun

The player's car gets a set of shotguns that are aimed to both sides of the car and slightly back. Firing them will make hit cars lose control. Around 4-5 shots.

## Assets

In the assets folder is a bunch of Kenney.nl car and racing assets. Try to use them to start with.

## Gameplay

The race starts with a classical red light for starting, going beep every time the color changes. A player that times their acceleration "perfectly" gets a slight acceleration boost at the start of the race. Different types of track (tarmac, gravel, ice) should have very different feels when it comes to skidding and stuff. Different types of cars should have different properties when it comes to acceleration, top speed etc. Players start their race and the race is won by a player "losing" all the other players... The game is one-camera view so a player that makes all other players get too far behind gains a point for that. First to five or six wins the race. 

When a player is crashed but all other players are still on the track, they are turned into an attack helicopter. This means they get a sight to use which can lock on (after 1-3 seconds) to a car and they can then shoot missiles that seek their target. 

## Engine

We are using bevy 0.20.1 (not added yet), our own UI framework (https://github.com/lavaeater/lava_ui_builder.git) to create menus etc. For physics, I want us to use Jolt physics and bindings, have a look at ~/projects/rust/bevy/aliens-vs-suburbia where we use jolt and have created our own bindings. I want us to break that out into a crate for reusability later. We are going to need controller support, obviously. 

## Codex Notes

### First playable design

- **Breakwater** is an original elevated coastal circuit. The road, driving line, surface boundaries and elimination checks share one centreline. Distance along it carries through the lap seam. Try forcing a rival wide where tarmac gives way to gravel or ice.
- Four cars race together. Bots take unclaimed seats so a single player can test a whole match. The last car running earns a point. Five wins the match. A simultaneous wipeout costs everyone the point.
- The camera follows the surviving pack. A gap of 32 metres knocks you out even on a hairpin. Eliminated drivers can still influence the round from the air.
- The Kenney Racing Kit includes four matching race cars. The exported scene roots are offset, so the visual origin needs correcting before matching a collider to each chassis.
- Aliens vs Suburbia already uses `oxijolt` with a custom Bevy integration. This game only needs a small part of that interface. Keep the planar rigid bodies in a separate crate so a future shared Bevy adapter can absorb them without taking on race rules.

![Four cars racing on Breakwater](docs/breakwater.png)

### Run the game

Use `cargo run` from this directory. The build uses Bevy 0.20.1, the native Jolt toolchain through `oxijolt` and a sibling [Lava UI Builder](https://github.com/lavaeater/lava_ui_builder.git) checkout at `../lava_ui_builder`. On a fresh machine, clone that repository alongside this one. The tested Lava UI revision is `5e119d1a1dbb401570bc31f8e0b61743342a8286`. Keep Cargo.lock for reproducible registry dependencies.

Choose Breakwater or [Highline](docs/highline.png) with **Tab** or **pad Y**. Press **Enter** on the [starting grid](docs/grid.png) for a solo race against three bots. To play locally, use the join controls below before starting. Press the same join control again to switch to the next unclaimed car. **Backspace** clears the grid. **Enter**, **Start** or the yellow Race button begins the match.

| Input | Join or switch | Steer | Accelerate | Brake / reverse | Fire |
| --- | --- | --- | --- | --- | --- |
| Keyboard 1 | W | A / D | W | S | Space |
| Keyboard 2 | Up | Left / Right | Up | Down | Right Shift |
| Gamepad | South (A) | Left stick | RT | LT | South (A) |

- Release the throttle during the red lights and accelerate as they turn green to get the launch boost. Steering is relative to the nose of the car.
- Each of the two pickup rows offers four boxes per lap. Collecting a box replaces your weapon. The machine gun fires automatically. Keep a rival in front for two seconds to lock the seeker, then fire. Mines arm after one second and can hit their owner.
- When eliminated, move your helicopter sight with the movement keys or left stick. Hold a rival in the sight for 1.5 seconds and fire. The sight follows the leader's motion between adjustments.
- **Esc** or **Select** returns to the lobby during play and quits from the lobby. **Enter** or **Start** after a win starts a rematch. A bot takes over if a controller disconnects.

### Test and tune

- `cargo test --workspace` runs the headless checks, including a complete bot match, four local inputs with simulated gamepads, weapon behaviour, lap transitions and Jolt contact response.
- `cargo run -- --demo` starts a four-bot match. Add `--shot 5 race.png` to capture a frame after five game seconds and exit.
- The prototype uses planar Jolt collisions with arcade steering, grip and scripted blast arcs. The first playtest should check physical controller dead zones, ice recovery, helicopter reload timing and whether the 32 m cutoff feels fair.
- Art comes from the supplied [Kenney Racing Kit](assets/kenney_racing-kit/License.txt). The menu and HUD use [Fira Sans Condensed](assets/fonts/OFL.txt).

### Feedback requested after playtesting

1. The shared chase camera follows the road tangent with a little lag, even during spins. Try handbrake turns with Left Shift, Right Ctrl or pad X, then countersteer to recover grip. Does the turn rate feel right on ice? The native Jolt four-wheel controller has a separate acceleration test in jolt-planar. The race keeps the arcade handling model for direct control over drifting.
2. Wrecks tumble under Jolt gravity and sink below the water while the pilot takes over. Cones break on contact. Check if impact shake makes it hard to follow the pack.
3. Run `cargo run -- --highline` for the second circuit. The gold-edged shortcut cuts across the northern bend. The striped bridge crest launches cars above 10 m/s. The tunnel has an open ribbed roof for visibility. Track rows in assets/tracks give X, Z, height and half-width in metres. Rebuild after edits. Check whether the shortcut pays for the risk.
4. Bots now look for a shove on straights and time attacks by relative position. Helicopters fly in formation with independent momentum. Check whether the red lock indicator and reload duration give enough warning.
5. M toggles music. The mix intensifies for the final pair, then drops for slow motion. The original instrumental comes from Sound. Engine and combat effects are synthesized. Check engine levels against the countdown and music.
6. Compare your races with the bot baseline below. Which cars feel too strong in a human match?

### Replaying the balance sweep

Run `cargo run --manifest-path crates/playtest/Cargo.toml -- 100` for seeds 1–100 on both tracks. This separate tool needs the sibling `../aliens-vs-suburbia/vendor/bevy_playtest` checkout. It batches 240 fixed ticks per harness frame and checks for nonfinite motion, reported violations and matches exceeding eight simulated minutes. Game bots drive the cars. The seed varies reaction times and target speeds. Replay a seed with `cargo run -- --demo --seed 15` and add `--highline` for circuit two.

| Initial sweep | Viper wins | Comet | Bison | Ghost | Rounds | Racing seconds per round | Falls |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Breakwater | 29 | 18 | 37 | 16 | 1178 | 12.06 | 1641 |
| Highline | 34 | 20 | 34 | 12 | 1218 | 12.02 | 1901 |

The shot and hit arrays report gun, mines, barrels, seeker, shotgun and helicopter in order. Gun counts include spent rounds without a target. Area hits count every affected car, including the owner. The first run recorded just 40 mine hits from 2,371 drops. Drivers often reached the mine before it armed.

Repeating those seeds after the bot fuse change gave 60 mine hits from 300 drops on Breakwater and 43 from 259 on Highline. Average active round times stayed near 12 seconds. Bison still won 69 matches across the two tracks and Ghost won 29. Human feedback would help separate handling balance from bot driving style.
