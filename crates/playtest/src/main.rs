//! Exercise the real race loop without loading rendering, audio or window plugins.
#[allow(dead_code)]
#[path = "../../../src/race/mod.rs"]
mod race;
#[path = "../../../src/track.rs"]
#[allow(dead_code)]
mod track;
use bevy::prelude::*;
use race::*;

#[derive(Default, Resource)]
struct Totals {
    wins: [u32; 4],
    shots: [u32; 6],
    hits: [u32; 6],
    ticks: u64,
    rounds: usize,
    falls: u32,
}

// Batch up to four simulated seconds per harness frame.
fn advance(
    mut race: ResMut<Race>,
    mut totals: ResMut<Totals>,
    mut poses: Query<(&Seat, &mut Transform)>,
) {
    if matches!(race.phase, Phase::Winner(_)) {
        return;
    }
    for _ in 0..240 {
        if matches!(race.phase, Phase::Winner(_)) {
            break;
        }
        let active = race.phase == Phase::Racing;
        if active {
            totals.ticks += 1;
        }
        let alive = race.drivers.each_ref().map(|d| !d.out);
        race.tick([None; 4]);
        race.sounds.clear();
        for (i, d) in race.drivers.iter().enumerate() {
            assert!(
                d.pos.is_finite() && d.velocity.is_finite() && d.heading.is_finite(),
                "seed {}",
                race.seed
            );
            if active
                && alive[i]
                && d.out
                && d.hp == 0
                && race.track.project(d.pos, d.progress).1 > race.track.at(d.progress).width
            {
                totals.falls += 1;
            }
        }
    }
    for (seat, mut pose) in &mut poses {
        let d = &race.drivers[seat.0];
        pose.translation = Vec3::new(d.pos.x, d.height(), d.pos.y);
    }
}
#[derive(Component)]
struct Seat(usize);

fn main() {
    let count: u32 = std::env::args()
        .nth(1)
        .map(|s| s.parse().unwrap())
        .unwrap_or(100);
    assert!(count > 0);
    for high in [false, true] {
        let mut totals = Totals::default();
        for seed in 1..=count {
            let mut race = Race::default();
            race.track = track::Track::load(high);
            race.seed = seed;
            race.reset(false);
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .insert_resource(race)
                .insert_resource(totals)
                .add_systems(Update, advance);
            for i in 0..4 {
                app.world_mut().spawn((Seat(i), Transform::default()));
            }
            let scenario=serde_json::from_value(serde_json::json!({"name":"race","bot":{"type":"chaos","seed":seed},"duration_s":2.0,"tps":60,"liveness":{"progress":{"mode":"off"}}})).unwrap();
            let report = bevy_playtest::run_scenario(&mut app, &scenario).unwrap();
            assert!(
                report.violations.is_empty() && report.error.is_none(),
                "seed {seed}: {:?} {:?}",
                report.error,
                report.violations
            );
            totals = app.world_mut().remove_resource().unwrap();
            let race = app.world().resource::<Race>();
            let Phase::Winner(winner) = race.phase else {
                panic!("stalled match, highline={high} seed={seed}");
            };
            assert_eq!(race.scores[winner], GOAL);
            totals.wins[winner] += 1;
            totals.rounds += race.round;
            for i in 0..6 {
                totals.shots[i] += race.shots_fired[i];
                totals.hits[i] += race.hits[i];
            }
        }
        println!(
            "{}: {count} matches, wins {:?}, {} rounds, {:.2} racing seconds/round, {} falls, shots {:?}, hits {:?}",
            if high { "Highline" } else { "Breakwater" },
            totals.wins,
            totals.rounds,
            totals.ticks as f64 / 60. / totals.rounds as f64,
            totals.falls,
            totals.shots,
            totals.hits
        );
    }
}
