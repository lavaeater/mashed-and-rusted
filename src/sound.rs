use crate::{Phase, Race, Seats};
use bevy::{audio::Volume, prelude::*};

#[derive(Component)]
pub enum Loop {
    Music,
    Motor(usize),
    Slide,
}
pub fn setup(mut commands: Commands, assets: Res<AssetServer>) {
    let mut spawn = |kind, path: &'static str| {
        commands.spawn((
            kind,
            AudioPlayer::new(assets.load(path)),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(0.)),
        ));
    };
    spawn(Loop::Music, "audio/breakwater.ogg");
    spawn(Loop::Slide, "audio/slide.ogg");
    for i in 0..4 {
        spawn(Loop::Motor(i), "audio/motor.ogg");
    }
}

pub fn mix(
    mut race: ResMut<Race>,
    seats: Res<Seats>,
    keys: Res<ButtonInput<KeyCode>>,
    mut muted: Local<bool>,
    mut loops: Query<(&Loop, &mut AudioSink)>,
    mut commands: Commands,
    assets: Res<AssetServer>,
    time: Res<Time>,
) {
    if keys.just_pressed(KeyCode::KeyM) {
        *muted = !*muted;
    }
    let racing = race.phase == Phase::Racing;
    for (kind, mut sink) in &mut loops {
        let (gain, speed) = match kind {
            Loop::Music => {
                let level = match race.phase {
                    Phase::Lobby => 0.21,
                    Phase::Racing if race.drivers.iter().filter(|d| !d.out).count() == 2 => 0.48,
                    Phase::Racing => 0.36,
                    Phase::Winner(_) => 0.55,
                    _ => 0.14,
                };
                (if *muted { 0. } else { level }, 1.)
            }
            Loop::Slide => {
                let sliding = race.drivers.iter().any(|d| {
                    !d.out
                        && d.air <= 0.
                        && d.velocity.length() > 6.
                        && (d.drift > 0.2
                            || d.skid > 0.
                            || d.velocity.dot(d.forward().perp()).abs() > 5.)
                });
                (if racing && sliding { 0.17 } else { 0. }, 1.)
            }
            Loop::Motor(i) => {
                let d = &race.drivers[*i];
                let speed = d.velocity.length();
                let gear = (speed / 8.).floor().min(3.);
                let rpm = 0.78 + 0.035 * speed + 0.076 * (speed - gear * 8.);
                (
                    if !racing || d.out {
                        0.
                    } else if seats.0[*i].is_some() {
                        0.16
                    } else {
                        0.045
                    },
                    rpm + *i as f32 * 0.02,
                )
            }
        };
        sink.set_speed(speed);
        let old = sink.volume().to_linear();
        sink.set_volume(Volume::Linear(
            old + (gain - old) * (time.delta_secs() * 9.).min(1.),
        ));
    }
    for path in std::mem::take(&mut race.sounds) {
        commands.spawn((
            AudioPlayer::new(assets.load(path)),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.42)),
        ));
    }
}
