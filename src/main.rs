mod race;
mod sound;
mod track;
mod ui;
mod view;

use bevy::{input::InputSystems, prelude::*};
use race::{Controls, Phase, Race};

fn main() {
    let demo = std::env::args().any(|a| a == "--demo");
    let mut race = Race::default();
    if std::env::args().any(|a| a == "--highline") {
        race.track = track::Track::load(true);
        race.reset(true);
    }
    if let Some(seed) = std::env::args().skip_while(|a| a != "--seed").nth(1) {
        race.seed = seed.parse().expect("integer seed");
    }
    if demo {
        race.reset(false);
    }
    let mut app = App::new();
    let mut args = std::env::args().skip_while(|a| a != "--shot").skip(1);
    if let (Some(delay), Some(path)) = (args.next(), args.next()) {
        use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};
        let delay: f32 = delay.parse().expect("--shot takes seconds and a PNG path");
        app.add_systems(
            Update,
            move |mut commands: Commands, time: Res<Time>, mut taken: Local<bool>| {
                if !*taken && time.elapsed_secs() >= delay {
                    *taken = true;
                    info!("Capturing {path} at {:.2} s", time.elapsed_secs());
                    let mut save = save_to_disk(path.clone());
                    commands.spawn(Screenshot::primary_window()).observe(
                        move |shot: On<ScreenshotCaptured>, mut exit: MessageWriter<AppExit>| {
                            save(shot);
                            exit.write(AppExit::Success);
                        },
                    );
                }
            },
        );
    }
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Mashed And Rusted".into(),
            resolution: (1280, 720).into(),
            ..default()
        }),
        ..default()
    }))
    .insert_resource(race)
    .insert_resource(Time::<Fixed>::from_hz(60.))
    .init_resource::<Seats>()
    .add_systems(Startup, (view::setup, ui::setup, sound::setup))
    .add_systems(PreUpdate, lobby.after(InputSystems))
    .add_systems(FixedUpdate, drive)
    .add_systems(
        Update,
        (
            view::palette,
            view::trails,
            view::update,
            view::ordnance,
            ui::update,
            sound::mix,
            finish_speed,
            audio,
        ),
    )
    .run();
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Device {
    Wasd,
    Arrows,
    Pad(Entity),
}

#[derive(Default, Resource)]
struct Seats([Option<Device>; 4]);

impl Seats {
    fn join(&mut self, device: Device) {
        if !self.0.contains(&Some(device))
            && let Some(s) = self.0.iter_mut().find(|s| s.is_none())
        {
            *s = Some(device);
        }
    }

    fn choose(&mut self, device: Device) {
        let Some(current) = self.0.iter().position(|&s| s == Some(device)) else {
            self.join(device);
            return;
        };
        if let Some(next) = (1..4)
            .map(|offset| (current + offset) % 4)
            .find(|&n| self.0[n].is_none())
        {
            self.0.swap(current, next);
        }
    }

    fn start(&mut self, race: &mut Race) {
        if self.0.iter().all(Option::is_none) {
            self.join(Device::Wasd);
        }
        race.reset(false);
    }
}

fn lobby(
    mut seats: ResMut<Seats>,
    mut race: ResMut<Race>,
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<(Entity, &Gamepad)>,
    mut exit: MessageWriter<AppExit>,
) {
    for s in &mut seats.0 {
        if let Some(Device::Pad(e)) = s
            && pads.get(*e).is_err()
        {
            *s = None;
        }
    }
    let menu = race.phase == Phase::Lobby;
    if keys.just_pressed(KeyCode::Escape)
        || pads
            .iter()
            .any(|(_, p)| p.just_pressed(GamepadButton::Select))
    {
        if menu {
            exit.write(AppExit::Success);
        } else {
            race.reset(true);
        }
        return;
    }
    if !menu && !matches!(race.phase, Phase::Winner(_)) {
        return;
    }
    if menu
        && (keys.just_pressed(KeyCode::Tab)
            || pads
                .iter()
                .any(|(_, p)| p.just_pressed(GamepadButton::North)))
    {
        race.track = track::Track::load(!race.track.high);
        race.reset(true);
    }
    if keys.just_pressed(KeyCode::Backspace) {
        *seats = default();
    }
    if keys.just_pressed(KeyCode::KeyW) {
        seats.choose(Device::Wasd);
    }
    if keys.just_pressed(KeyCode::ArrowUp) {
        seats.choose(Device::Arrows);
    }
    let mut start = keys.just_pressed(KeyCode::Enter);
    for (e, p) in &pads {
        if p.just_pressed(GamepadButton::South) {
            seats.choose(Device::Pad(e));
        }
        if p.just_pressed(GamepadButton::Start) {
            seats.join(Device::Pad(e));
        }
        start |= p.just_pressed(GamepadButton::Start);
    }
    if start {
        seats.start(&mut race);
    }
}

fn drive(
    mut race: ResMut<Race>,
    seats: Res<Seats>,
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
) {
    use KeyCode::*;
    let keyboard = |[up, left, down, right, fire, slide]: [KeyCode; 6]| {
        let pressed = |k| u8::from(keys.pressed(k)) as f32;
        let steer = pressed(right) - pressed(left);
        Controls {
            steer,
            gas: pressed(up),
            brake: pressed(down),
            handbrake: keys.pressed(slide),
            fire: keys.pressed(fire),
            aim: Vec2::new(steer, pressed(down) - pressed(up)).clamp_length_max(1.),
        }
    };
    race.tick(seats.0.map(|seat| {
        Some(match seat? {
            Device::Wasd => keyboard([KeyW, KeyA, KeyS, KeyD, Space, ShiftLeft]),
            Device::Arrows => keyboard([
                ArrowUp,
                ArrowLeft,
                ArrowDown,
                ArrowRight,
                ShiftRight,
                ControlRight,
            ]),
            Device::Pad(e) => {
                let p = pads.get(e).ok()?;
                let stick = p.left_stick();
                let axis = |v: f32| if v.abs() > 0.14 { v } else { 0. };
                Controls {
                    steer: axis(stick.x),
                    gas: p.get(GamepadButton::RightTrigger2).unwrap_or_default(),
                    brake: p.get(GamepadButton::LeftTrigger2).unwrap_or_default(),
                    handbrake: p.pressed(GamepadButton::West),
                    fire: p.pressed(GamepadButton::South),
                    aim: Vec2::new(axis(stick.x), -axis(stick.y)).clamp_length_max(1.),
                }
            }
        })
    }));
}

fn audio(mut race: ResMut<Race>, mut commands: Commands, mut tones: ResMut<Assets<Pitch>>) {
    if let Some(hz) = race.beep.take() {
        let duration = std::time::Duration::from_millis(if hz > 500. { 290 } else { 125 });
        commands.spawn((
            AudioPlayer(tones.add(Pitch::new(hz, duration))),
            PlaybackSettings::DESPAWN,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn four_seats_receive_independent_input_and_disconnect_gives_control_to_bot() {
        let mut app = App::new();
        app.init_resource::<Race>()
            .init_resource::<Seats>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(Update, (lobby, drive).chain());
        let world = app.world_mut();
        let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
        keys.press(KeyCode::KeyW);
        keys.press(KeyCode::ArrowUp);
        let mut first = Gamepad::default();
        first.digital_mut().press(GamepadButton::Start);
        first.analog_mut().set(GamepadButton::RightTrigger2, 0.8);
        first.analog_mut().set(GamepadAxis::LeftStickX, 0.6);
        let first = world.spawn(first).id();
        let mut second = Gamepad::default();
        second.digital_mut().press(GamepadButton::South);
        let second = world.spawn(second).id();
        app.update();
        let world = app.world_mut();
        assert_eq!(world.resource::<Race>().phase, Phase::Countdown);
        let seats = world.resource::<Seats>().0;
        assert!(seats.contains(&Some(Device::Pad(second))));
        let i = seats
            .iter()
            .position(|&s| s == Some(Device::Pad(first)))
            .unwrap();
        world
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(KeyCode::ArrowUp);
        world.resource_mut::<Race>().phase = Phase::Racing;
        for _ in 0..15 {
            app.update();
        }
        let cars = &app.world().resource::<Race>().drivers;
        assert!(cars[0].velocity.y < 0.);
        assert_eq!(cars[1].velocity, Vec2::ZERO);
        assert!(cars[i].heading > 0. && cars[i].velocity.y < 0.);
        app.world_mut().despawn(first);
        app.update();
        assert_eq!(app.world().resource::<Seats>().0[i], None);
    }

    #[test]
    fn change_track_keeps_players_and_regrids() {
        let mut app = App::new();
        app.init_resource::<Race>()
            .init_resource::<Seats>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(Update, lobby);
        app.world_mut().resource_mut::<Seats>().join(Device::Arrows);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Tab);
        app.update();
        assert!(app.world().resource::<Race>().track.high);
        assert_eq!(app.world().resource::<Seats>().0[0], Some(Device::Arrows));
    }
    #[test]
    fn changing_car_skips_other_players_and_wraps() {
        let mut seats = Seats::default();
        seats.choose(Device::Wasd);
        seats.choose(Device::Arrows);
        seats.choose(Device::Wasd);
        assert_eq!(
            seats.0,
            [None, Some(Device::Arrows), Some(Device::Wasd), None]
        );
        seats.choose(Device::Wasd);
        seats.choose(Device::Wasd);
        assert_eq!(
            seats.0,
            [Some(Device::Wasd), Some(Device::Arrows), None, None]
        );
    }
}

fn finish_speed(race: Res<Race>, mut clock: ResMut<Time<Virtual>>) {
    let slow = matches!(race.phase, Phase::Result(_) | Phase::Winner(_)) && race.elapsed < 0.44;
    clock.set_relative_speed(if slow { 0.34 } else { 1. });
}
