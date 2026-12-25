mod combat;

use crate::track::{EDGE, LANES, Surface, Track};
use bevy::prelude::*;
pub use combat::{Effect, Pickup, Projectile, Weapon};
use jolt_planar::{Body, Motion, PlanarWorld};

pub const DT: f32 = 1. / 60.;
pub const GOAL: u8 = 5;
const GAP: f32 = 32.;
pub const NAMES: [&str; 4] = ["Viper", "Comet", "Bison", "Ghost"];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Lobby,
    Countdown,
    Racing,
    Result(Option<usize>),
    Winner(usize),
}

#[derive(Default, Clone, Copy)]
pub struct Controls {
    pub handbrake: bool,
    pub steer: f32,
    pub gas: f32,
    pub brake: f32,
    pub fire: bool,
    pub aim: Vec2,
}

#[derive(Default, Clone, Copy)]
pub struct Lock {
    pub target: Option<usize>,
    pub time: f32,
}

pub struct Driver {
    pub pos: Vec2,
    pub velocity: Vec2,
    pub heading: f32,
    pub progress: f32,
    pub out: bool,
    pub heli: Vec2,
    pub flight: Vec2,
    pub sight: Vec2,
    pub lock: Lock,
    pub hp: i32,
    pub weapon: Option<Weapon>,
    pub ammo: u8,
    pub cooldown: f32,
    pub boost: f32,
    pub air: f32,
    pub jump: f32,
    pub road: f32,
    pub skid: f32,
    pub lean: Vec2,
    pub drift: f32,
    spin: f32,
    gas_held: bool,
}

impl Driver {
    fn new(track: &Track, distance: f32, lane: f32) -> Self {
        let start = track.at(distance);
        Self {
            pos: start.lane(lane * start.width / EDGE),
            velocity: Vec2::ZERO,
            heading: Vec2::NEG_Y.angle_to(start.dir),
            progress: distance,
            out: false,
            heli: start.pos + Vec2::Y * 7.,
            flight: Vec2::ZERO,
            sight: Vec2::ZERO,
            lock: Lock::default(),
            hp: 100,
            weapon: None,
            ammo: 0,
            cooldown: 0.,
            boost: 0.,
            air: 0.,
            jump: 0.,
            road: start.height,
            skid: 0.,
            lean: Vec2::ZERO,
            drift: 0.,
            spin: 0.,
            gas_held: false,
        }
    }

    pub fn forward(&self) -> Vec2 {
        Vec2::from_angle(self.heading).rotate(Vec2::NEG_Y)
    }

    pub fn height(&self) -> f32 {
        self.road + 10. * self.jump * (1. - self.jump) + 16. * self.air * (1. - self.air)
    }

    fn drive(&mut self, i: usize, input: Controls, surface: Surface) {
        let acceleration = [14., 17., 12., 15.][i];
        let top = [29., 26., 30., 27.5][i];
        let grip = surface.grip() * [1., 0.92, 0.87, 1.18][i];
        self.cooldown = (self.cooldown - DT).max(0.);
        self.boost = (self.boost - DT).max(0.);
        self.air = (self.air - DT).max(0.);
        self.skid = (self.skid - DT).max(0.);
        self.heading += self.spin * DT;
        self.spin *= 0.94;
        self.jump = (self.jump - DT * 1.35).max(0.);
        if self.air > 0. || self.jump > 0. {
            return;
        }
        let control = if self.skid > 0. { 0.24 } else { 1. };
        let speed = self.velocity.dot(self.forward());
        let steer =
            input.steer * (speed.abs() / 4.).clamp(0.18, 1.) * if speed < -0.5 { -1. } else { 1. };
        let slip = self.velocity.dot(self.forward().perp());
        let counter = steer * slip > 1.;
        let slide = if input.handbrake && speed > 5. {
            1.
        } else {
            0.
        };
        self.drift += (slide - self.drift) * if counter { 0.27 } else { 0.12 };
        let grip = grip * (1. - self.drift * 0.84) * if counter { 1.45 } else { 1. };
        self.spin += steer * self.drift * DT * 3.;
        self.lean = self.lean.lerp(
            Vec2::new(
                steer * speed * 0.004,
                (input.gas - input.brake * 2.) * 0.034,
            ),
            0.14,
        );
        self.heading +=
            steer * (1. + self.drift * 0.32) * (2.65 - speed.abs() * 0.03) * DT * control;
        let fwd = self.forward();
        let side = fwd.perp();
        let throttle = input.gas * acceleration * if self.boost > 0. { 1.75 } else { 1. };
        let brake = input.brake * if speed > 0. { 24. } else { 9. };
        let drag = if surface == Surface::Gravel {
            0.24
        } else {
            0.11
        };
        self.velocity += fwd * (throttle - brake) * DT * control;
        self.velocity -= side * self.velocity.dot(side) * (grip * DT * control);
        self.velocity *= 1. - (drag + self.drift * 0.65) * DT;
        self.velocity = self
            .velocity
            .clamp_length_max(if speed < 0. { 9. } else { top });
    }
}

#[derive(Resource)]
pub struct Race {
    pub wrecks: [Option<Body>; 4],
    pub props: Vec<Option<Vec2>>,
    pub shake: f32,
    pub seed: u32,
    pub shots_fired: [u32; 6],
    pub hits: [u32; 6],
    pub chase: Vec2,
    pub phase: Phase,
    pub elapsed: f32,
    pub track: Track,
    pub drivers: [Driver; 4],
    pub scores: [u8; 4],
    pub pickups: Vec<Pickup>,
    pub shots: Vec<Projectile>,
    pub effects: Vec<Effect>,
    pub sounds: Vec<&'static str>,
    pub beep: Option<f32>,
    pub round: usize,
    physics: PlanarWorld,
    bodies: [Body; 4],
}

impl Default for Race {
    fn default() -> Self {
        let track = Track::breakwater();
        let mut physics = PlanarWorld::default();
        let bodies = [1060., 900., 1370., 1000.]
            .map(|mass| physics.add_box(Vec3::new(1.95, 1.05, 3.8), mass));
        Self {
            drivers: LANES.map(|lane| Driver::new(&track, 0., lane)),
            track,
            physics,
            bodies,
            wrecks: default(),
            props: vec![],
            shake: 0.,
            seed: 0,
            shots_fired: [0; 6],
            hits: [0; 6],
            chase: Vec2::NEG_Y,
            phase: Phase::Lobby,
            elapsed: 0.,
            scores: [0; 4],
            pickups: vec![],
            shots: vec![],
            effects: vec![],
            sounds: vec![],
            beep: None,
            round: 0,
        }
    }
}

impl Race {
    pub fn reset(&mut self, lobby: bool) {
        self.shots_fired = [0; 6];
        self.hits = [0; 6];
        self.scores = [0; 4];
        self.round = 0;
        self.grid(0.);
        if lobby {
            self.phase = Phase::Lobby;
            self.beep = None;
            self.pickups.clear();
        }
    }

    pub fn wreck_pose(&self, i: usize) -> Option<(Vec3, Quat)> {
        self.wrecks[i].as_ref().map(|body| self.physics.pose(body))
    }
    fn grid(&mut self, start: f32) {
        for wreck in &mut self.wrecks {
            if let Some(body) = wreck.take() {
                self.physics.remove(body);
            }
        }
        self.shake = 0.;
        self.props = (0..24)
            .map(|k| {
                Some(
                    self.track
                        .at((k as f32 + 0.5) * self.track.length / 24.)
                        .lane(if k % 2 == 0 { 7.3 } else { -7.3 }),
                )
            })
            .collect();
        self.drivers =
            std::array::from_fn(|i| Driver::new(&self.track, start, LANES[(i + self.round) % 4]));
        self.shots.clear();
        self.effects.clear();
        self.place_pickups(start);
        self.chase = self.track.at(start).dir;
        self.phase = Phase::Countdown;
        self.elapsed = 0.;
        self.beep = Some(440.);
        self.round += 1;
    }

    pub fn leader(&self) -> Option<usize> {
        (0..4).filter(|&i| !self.drivers[i].out).max_by(|&a, &b| {
            self.drivers[a]
                .progress
                .total_cmp(&self.drivers[b].progress)
        })
    }

    pub fn pack_bounds(&self) -> (Vec2, Vec2) {
        let mut min = Vec2::splat(f32::INFINITY);
        let mut max = -min;
        for d in self.drivers.iter().filter(|d| !d.out) {
            min = min.min(d.pos);
            max = max.max(d.pos);
        }
        (min, max)
    }

    // Estimate arrival along the road, including bends. A close pursuer
    // will already have passed the drop point when the fuse arms.
    fn mine_opportunity(&self, i: usize) -> bool {
        let car = &self.drivers[i];
        let road = self.track.at(car.progress);
        let lateral = (car.pos - road.pos).dot(road.dir.perp());
        self.drivers.iter().any(|other| {
            let gap = car.progress - other.progress - 2.;
            if other.out || gap < 5. || other.air > 0. {
                return false;
            }
            let approach = self.track.at(other.progress);
            let speed = other.velocity.dot(approach.dir).max(8.);
            let eta = gap / speed;
            let lane = (other.pos - approach.pos).dot(approach.dir.perp());
            (1.02..2.4).contains(&eta) && (lane - lateral).abs() < 2.4
        })
    }

    fn bot(&self, i: usize) -> Controls {
        let d = &self.drivers[i];
        if d.out {
            return Controls {
                fire: d.cooldown <= 0. && self.elapsed > 5.,
                ..default()
            };
        }
        let speed = d.velocity.length();
        let look = self.track.at(d.progress + 6. + speed * 0.36);
        let lane = LANES[(i + self.round - 1) % 4] * 0.81;
        let aim = look.lane(lane * look.width / EDGE) - d.pos;
        let mut angle = d.forward().angle_to(aim);
        let turn = look
            .dir
            .angle_to(self.track.at(look.distance + 14.).dir)
            .abs();
        let rival = self
            .drivers
            .iter()
            .enumerate()
            .filter(|(j, o)| *j != i && !o.out)
            .map(|(_, o)| o.pos - d.pos)
            .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()));
        let mut fire = false;
        if let Some(delta) = rival {
            let ahead = delta.dot(d.forward());
            let side = delta.dot(d.forward().perp());
            if turn < 0.32
                && speed > 14.
                && (0.5..6.).contains(&ahead)
                && side.abs() < 4.
                && self.elapsed > 2.
            {
                angle += side * 0.095;
            }
            fire = match d.weapon {
                Some(Weapon::Shotgun) => {
                    delta.length() < 9. && ahead < 1. && side.abs() > ahead.abs() * 0.7
                }
                Some(Weapon::Mines) => self.mine_opportunity(i),
                Some(Weapon::Barrels) => ahead < 0. && side.abs() < 4. && speed > 11.,
                Some(Weapon::Seeker) => d.lock.time >= d.lock_duration(),
                _ => false,
            };
        }
        let grip = self.track.surface(look.distance).grip();
        let desired = (25. + (i as f32 - 1.5) * 0.8 - turn * 10. - (10. - grip) * 0.78).max(12.);
        // Reproducible differences in reaction time and pace for balance runs.
        let noise = self
            .seed
            .wrapping_mul(2654435761)
            .rotate_left((self.round + i * 8) as u32);
        let reaction = if self.seed == 0 {
            0.06 * i as f32 + 0.07
        } else {
            0.04 + (noise & 255) as f32 * 0.001
        };
        let desired = desired
            + if self.seed == 0 {
                0.
            } else {
                ((noise >> 8) & 255) as f32 / 100. - 1.275
            };
        let ready = self.phase == Phase::Racing && self.elapsed > reaction;
        Controls {
            steer: (angle * 2.4).clamp(-1., 1.),
            gas: if ready && speed < desired { 1. } else { 0. },
            brake: if speed > desired + 2. { 0.6 } else { 0. },
            fire: fire && d.cooldown <= 0.,
            ..default()
        }
    }

    pub fn tick(&mut self, inputs: [Option<Controls>; 4]) {
        if matches!(self.phase, Phase::Winner(_)) {
            self.elapsed += DT;
        }
        self.shake *= 0.86;
        if matches!(self.phase, Phase::Result(_) | Phase::Winner(_))
            && self.wrecks.iter().any(Option::is_some)
        {
            self.physics.step(DT);
        }
        for wreck in &mut self.wrecks {
            if let Some(body) = wreck.as_ref()
                && self.physics.pose(body).0.y < -6.
            {
                self.physics.remove(wreck.take().unwrap());
            }
        }
        self.effects.retain_mut(|e| {
            e.life -= DT;
            e.life > 0.
        });
        if matches!(self.phase, Phase::Lobby | Phase::Winner(_)) {
            return;
        }
        let before = self.elapsed;
        self.elapsed += DT;
        let controls = std::array::from_fn::<_, 4, _>(|i| inputs[i].unwrap_or_else(|| self.bot(i)));
        match self.phase {
            Phase::Countdown => {
                if self.elapsed.floor() > before.floor() {
                    self.beep = Some(440.);
                }
                for (d, c) in self.drivers.iter_mut().zip(controls) {
                    if c.gas > 0.25 && !d.gas_held && self.elapsed >= 2.88 {
                        d.boost = 0.8;
                    }
                    d.gas_held = c.gas > 0.25;
                }
                if self.elapsed >= 3. {
                    self.phase = Phase::Racing;
                    self.elapsed = 0.;
                    self.beep = Some(880.);
                }
                return;
            }
            Phase::Result(winner) => {
                if self.elapsed >= 2.4 {
                    let start =
                        winner.map_or(self.drivers[0].progress, |i| self.drivers[i].progress);
                    self.grid(start);
                }
                return;
            }
            Phase::Racing => {}
            _ => return,
        }

        for (i, d) in self.drivers.iter_mut().enumerate() {
            let input = controls[i];
            if !d.out {
                if self.elapsed < 0.16 && input.gas > 0.25 && !d.gas_held {
                    d.boost = 0.8;
                }
                d.gas_held = input.gas > 0.25;
                d.drive(i, input, self.track.surface(d.progress));
            }
            self.physics.set_motion(
                &self.bodies[i],
                Motion {
                    position: d.pos,
                    velocity: if d.out { Vec2::ZERO } else { d.velocity },
                    heading: d.heading,
                    elevation: if d.out {
                        -5. - i as f32 * 2.
                    } else {
                        d.height()
                    },
                },
            );
        }
        self.physics.step(DT);
        for (i, d) in self.drivers.iter_mut().enumerate().filter(|(_, d)| !d.out) {
            let (pos, v) = self.physics.read_motion(&self.bodies[i]);
            let impulse = v - d.velocity;
            if impulse.length() > 4. {
                self.sounds.push("audio/crash.ogg");
                self.shake = 0.16;
                self.effects.push(Effect::blast(pos, 1.4));
                d.skid = 0.24;
                d.spin += impulse.dot(d.forward().perp()) * 0.22;
            }
            d.pos = pos;
            d.velocity = v;
            let (s, offset) = self.track.project(pos, d.progress);
            if self.track.launch(d.progress, s) && v.length() > 10. {
                d.jump = 1.;
            }
            let section = self.track.at(s);
            d.road = section.height;
            d.progress = s;
            for prop in &mut self.props {
                if let Some(p) = *prop
                    && d.air <= 0.
                    && p.distance(pos) < 1.55
                {
                    *prop = None;
                    d.velocity *= 0.89;
                    self.effects.push(Effect::blast(p, 2.));
                    self.shake = 0.12;
                }
            }

            if offset > section.width && d.air <= 0. && d.jump <= 0. && !self.track.on_cut(pos) {
                d.hp = 0;
            }
        }
        self.combat(controls, inputs.map(|c| c.is_none()));
        self.eliminate();
        if let Some(i) = self.leader() {
            let dir = self.track.at(self.drivers[i].progress + 3.).dir;
            self.chase = Vec2::from_angle(self.chase.angle_to(dir) * 0.09)
                .rotate(self.chase)
                .normalize();
        }
    }

    fn eliminate(&mut self) {
        let best = self
            .drivers
            .iter()
            .filter(|d| !d.out && d.hp > 0)
            .map(|d| d.progress)
            .fold(f32::NEG_INFINITY, f32::max);
        let centre = self.track.at(if best.is_finite() { best } else { 0. }).pos;
        for (i, d) in self.drivers.iter_mut().enumerate() {
            if !d.out && (d.hp <= 0 || best - d.progress > GAP) {
                let v = d.velocity * 0.72;
                self.wrecks[i] = Some(self.physics.wreck(
                    Vec3::new(d.pos.x, 1.8 + d.height(), d.pos.y),
                    Vec3::new(v.x, 6., v.y),
                    Quat::from_rotation_y(-d.heading),
                    Vec3::new(3., 2., 8.),
                ));
                self.sounds.push("audio/crash.ogg");
                self.shake = 0.38;
                d.out = true;
                d.lock = Lock::default();
                d.sight = centre;
                d.heli = centre - self.chase * 8.;
                d.cooldown = 1.;
                self.effects.push(Effect::blast(d.pos, 3.));
            }
        }
        if self.drivers.iter().filter(|d| !d.out).count() <= 1 {
            let winner = self.leader();
            self.shots.clear();
            for d in &mut self.drivers {
                d.lock = Lock::default();
            }
            self.phase = Phase::Result(winner);
            self.elapsed = 0.;
            if let Some(i) = winner {
                self.scores[i] += 1;
                if self.scores[i] >= GOAL {
                    self.phase = Phase::Winner(i);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mine_tactics_consider_the_fuse_and_all_pursuers() {
        let mut race = Race::default();
        for (i, s) in [26., 21., 19., 14.].into_iter().enumerate() {
            let road = race.track.at(s);
            let d = &mut race.drivers[i];
            d.progress = s;
            d.pos = road.pos;
            d.velocity = road.dir * 18.;
        }
        assert!(!race.mine_opportunity(0));
        race.drivers[3].progress = 1.;
        race.drivers[3].pos = race.track.at(1.).pos;
        assert!(race.mine_opportunity(0));
    }
    #[test]
    fn early_throttle_misses_boost() {
        let mut r = Race::default();
        r.reset(false);
        while r.phase == Phase::Countdown {
            let on = Some(Controls {
                gas: 1.,
                ..default()
            });
            r.tick([
                on,
                if r.elapsed > 2.93 {
                    on
                } else {
                    Some(default())
                },
                None,
                None,
            ]);
        }
        assert_eq!(r.drivers[0].boost, 0.);
        assert!(r.drivers[1].boost > 0.);
    }

    #[test]
    fn helicopter_then_one_point_then_new_grid() {
        let mut r = Race::default();
        r.reset(false);
        r.phase = Phase::Racing;
        r.drivers[0].progress = GAP + 1.;
        r.drivers[1].progress = 5.;
        r.eliminate();
        assert!(r.drivers[2].out && r.drivers[3].out);
        assert_eq!(r.phase, Phase::Racing);
        r.drivers[1].hp = 0;
        r.eliminate();
        assert_eq!(r.phase, Phase::Result(Some(0)));
        for _ in 0..150 {
            r.tick([None; 4]);
        }
        assert_eq!(r.scores, [1, 0, 0, 0]);
        assert_eq!(r.phase, Phase::Countdown);
        assert!(r.drivers.iter().all(|d| !d.out));
    }

    #[test]
    fn grip_controls_lateral_slide() {
        let mut r = Race::default();
        let slide = [Surface::Tarmac, Surface::Gravel, Surface::Ice].map(|surface| {
            let d = &mut r.drivers[0];
            d.velocity = Vec2::new(8., -10.);
            for _ in 0..15 {
                d.drive(0, Controls::default(), surface);
            }
            d.velocity.x
        });
        assert!(slide[0] < slide[1] && slide[1] < slide[2]);
    }

    #[test]
    fn simultaneous_wipeout_does_not_award_a_point() {
        let mut r = Race::default();
        r.reset(false);
        r.phase = Phase::Racing;
        for car in &mut r.drivers {
            car.hp = 0;
        }
        r.eliminate();
        assert_eq!(r.phase, Phase::Result(None));
        assert_eq!(r.scores, [0; 4]);
    }

    #[test]
    fn bots_finish_a_match() {
        let mut r = Race::default();
        r.reset(false);
        for _ in 0..60 * 600 {
            r.tick([None; 4]);
            if let Phase::Winner(i) = r.phase {
                assert_eq!(r.scores[i], GOAL);
                return;
            }
        }
        panic!("no winner after 10 minutes: {:?}", r.scores);
    }
}
