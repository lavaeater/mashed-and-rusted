use super::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Weapon {
    Gun,
    Mines,
    Barrels,
    Seeker,
    Shotgun,
}

impl Weapon {
    pub fn name(self) -> &'static str {
        match self {
            Self::Gun => "AUTO MG",
            Self::Mines => "MINES",
            Self::Barrels => "BARRELS",
            Self::Seeker => "SEEKER",
            Self::Shotgun => "SHOTGUN",
        }
    }

    fn charges(self) -> u8 {
        match self {
            Self::Gun => 32,
            Self::Mines | Self::Barrels => 2,
            Self::Seeker => 1,
            Self::Shotgun => 5,
        }
    }
}

pub struct Pickup {
    pub pos: Vec2,
    pub weapon: Weapon,
    pub taken: bool,
    distance: f32,
    claimed: [bool; 4],
}

pub enum Projectile {
    Mine {
        pos: Vec2,
        age: f32,
    },
    Barrel {
        pos: Vec2,
        velocity: Vec2,
        age: f32,
    },
    Missile {
        pilot: bool,
        pos: Vec2,
        dir: Vec2,
        target: usize,
        age: f32,
    },
}

pub struct Effect {
    pub pos: Vec2,
    pub end: Option<Vec2>,
    pub radius: f32,
    pub life: f32,
}

impl Effect {
    pub fn blast(pos: Vec2, radius: f32) -> Self {
        Self {
            pos,
            end: None,
            radius,
            life: 0.38,
        }
    }
    fn tracer(pos: Vec2, end: Vec2) -> Self {
        Self {
            pos,
            end: Some(end),
            radius: 0.,
            life: 0.09,
        }
    }
}

impl Driver {
    pub fn copter_pos(&self, _i: usize) -> Vec2 {
        self.heli
    }

    fn hit(&mut self, damage: i32, kick: Vec2, skid: f32) {
        self.hp -= damage;
        self.velocity += kick;
        self.skid = self.skid.max(skid);
        self.spin = (self.spin + kick.dot(self.forward().perp()) * 0.52).clamp(-4., 4.);
    }

    fn aim(&mut self, target: Option<usize>) {
        if self.lock.target != target || target.is_none() {
            self.lock = Lock { target, time: 0. };
        } else {
            self.lock.time += DT;
        }
    }

    pub fn lock_duration(&self) -> f32 {
        if self.out { 1.5 } else { 2. }
    }
}

impl Race {
    pub(super) fn place_pickups(&mut self, start: f32) {
        self.pickups.clear();
        let types = [
            Weapon::Gun,
            Weapon::Mines,
            Weapon::Barrels,
            Weapon::Seeker,
            Weapon::Shotgun,
        ];
        for row in 0..2 {
            let distance = start + 26. + row as f32 * self.track.length / 2.;
            for (lane, offset) in LANES.iter().enumerate() {
                self.pickups.push(Pickup {
                    pos: self
                        .track
                        .at(distance)
                        .lane(*offset * self.track.at(distance).width / EDGE),
                    weapon: types[(self.round + row * 2 + lane) % types.len()],
                    distance,
                    taken: false,
                    claimed: [false; 4],
                });
            }
        }
    }

    fn collect(&mut self) {
        let Some(leader) = self.leader() else {
            return;
        };
        let front = self.drivers[leader].progress;
        for row in self.pickups.chunks_exact_mut(4) {
            if front > row[0].distance + GAP + 4. {
                for b in &mut *row {
                    b.distance += self.track.length;
                    b.taken = false;
                    b.claimed = [false; 4];
                }
            }
            for (i, d) in self.drivers.iter_mut().enumerate() {
                if d.out
                    || d.air > 0.
                    || row[0].claimed[i]
                    || (d.progress - row[0].distance).abs() > 3.
                {
                    continue;
                }
                if let Some(b) = row
                    .iter_mut()
                    .find(|b| !b.taken && b.pos.distance(d.pos) < 1.86)
                {
                    b.taken = true;
                    d.weapon = Some(b.weapon);
                    d.ammo = b.weapon.charges();
                    d.lock = Lock::default();
                    d.cooldown = 0.25;
                    row[0].claimed[i] = true;
                }
            }
        }
    }

    fn nearest(
        &self,
        owner: usize,
        origin: Vec2,
        range: f32,
        in_arc: impl Fn(Vec2) -> bool,
    ) -> Option<usize> {
        (0..4)
            .filter(|&j| {
                let d = &self.drivers[j];
                let delta = d.pos - origin;
                j != owner
                    && !d.out
                    && d.hp > 0
                    && delta.length() < range
                    && in_arc(delta.normalize_or_zero())
            })
            .min_by(|&a, &b| {
                self.drivers[a]
                    .pos
                    .distance_squared(origin)
                    .total_cmp(&self.drivers[b].pos.distance_squared(origin))
            })
    }

    fn helicopter(&mut self, i: usize, input: Controls, bot: bool) {
        let Some(front) = self.leader() else {
            return;
        };
        let leader = &self.drivers[front];
        let centre = leader.pos;
        let sight = if bot {
            centre
        } else {
            let cursor = self.drivers[i].sight
                + (leader.velocity + self.chase.perp().rotate(input.aim) * 22.) * DT;
            let (min, max) = self.pack_bounds();
            cursor.clamp(min - 4., max + 4.)
        };
        let target = self.nearest(i, sight, 3.8, |_| true);
        let intercept = target.map(|j| self.drivers[j].pos + self.drivers[j].velocity * 0.25);
        let escort = sight - self.chase * 7. + self.chase.perp() * (i as f32 - 1.5) * 3.;
        let feed = leader.velocity;
        let pilot = &mut self.drivers[i];
        pilot.flight += (feed + (escort - pilot.heli) * 4. - pilot.flight) * DT * 7.;
        pilot.heli += pilot.flight.clamp_length_max(40.) * DT;
        pilot.sight = sight;
        pilot.cooldown = (pilot.cooldown - DT).max(0.);
        pilot.aim(target);
        if let (Some(target), Some(aim)) = (target, intercept)
            && pilot.lock.time >= pilot.lock_duration()
            && input.fire
            && pilot.cooldown <= 0.
        {
            self.sounds.push("audio/rocket.ogg");
            self.shots.push(Projectile::Missile {
                pilot: true,
                pos: pilot.copter_pos(i),
                dir: (aim - pilot.copter_pos(i))
                    .try_normalize()
                    .unwrap_or(Vec2::NEG_Y),
                target,
                age: 0.,
            });
            self.shots_fired[5] += 1;
            pilot.lock = Lock::default();
            pilot.cooldown = if bot { 7. } else { 3. };
        }
    }

    fn fire(&mut self, i: usize, trigger: bool) {
        let d = &self.drivers[i];
        let Some(weapon) = d.weapon else {
            return;
        };
        let pos = d.pos;
        let f = d.forward();
        let side = f.perp();
        let target = self.nearest(i, pos, 34., |dir| dir.dot(f) > 15_f32.to_radians().cos());
        if weapon == Weapon::Seeker {
            self.drivers[i].aim(target);
        }
        let d = &self.drivers[i];
        if d.cooldown > 0. || d.air > 0. || (!trigger && weapon != Weapon::Gun) {
            return;
        }
        let cooldown = match weapon {
            Weapon::Gun => {
                if let Some(j) = target {
                    self.sounds.push("audio/burst.ogg");
                    self.effects.push(Effect::tracer(pos, self.drivers[j].pos));
                    let kick = if d.ammo % 2 == 0 { 1.1 } else { -0.9 };
                    self.hits[0] += 1;
                    self.drivers[j].hit(2, side * kick, 0.12);
                }
                0.1
            }
            Weapon::Mines => {
                self.shots.push(Projectile::Mine {
                    pos: pos - f * 2.,
                    age: 0.,
                });
                0.8
            }
            Weapon::Barrels => {
                self.shots.push(Projectile::Barrel {
                    pos: pos - f * 2.,
                    velocity: d.velocity * 0.38,
                    age: 0.,
                });
                0.85
            }
            Weapon::Seeker => {
                let Some(target) = target else {
                    return;
                };
                if d.lock.time < d.lock_duration() {
                    return;
                }
                self.sounds.push("audio/rocket.ogg");
                self.shots.push(Projectile::Missile {
                    pilot: false,
                    pos: pos + f * 2.,
                    dir: f,
                    target,
                    age: 0.,
                });
                1.
            }
            Weapon::Shotgun => {
                self.sounds.push("audio/burst.ogg");
                for sign in [-1., 1.] {
                    let axis = (side * sign - f * 0.33).normalize();
                    for angle in [-0.55, 0., 0.55] {
                        self.effects.push(Effect::tracer(
                            pos,
                            pos + Vec2::from_angle(angle).rotate(axis) * 10.,
                        ));
                    }
                    for (j, other) in self.drivers.iter_mut().enumerate() {
                        let delta = other.pos - pos;
                        if j != i
                            && !other.out
                            && delta.length() < 10.
                            && delta.normalize_or_zero().dot(axis) > 0.80
                        {
                            self.hits[4] += 1;
                            other.hit(13, axis * 5.5, 0.48);
                        }
                    }
                }
                0.65
            }
        };
        let d = &mut self.drivers[i];
        self.shots_fired[weapon as usize] += 1;
        d.cooldown = cooldown;
        d.ammo -= 1;
        if d.ammo == 0 {
            d.weapon = None;
            d.lock = Lock::default();
        }
    }

    fn ordnance(&mut self) {
        self.shots.retain_mut(|shot| {
            let (origin, radius, damage, index) = match shot {
                Projectile::Mine { pos, age } => {
                    *age += DT;
                    if *age < 1.
                        || !self.drivers.iter().any(|d| {
                            !d.out && d.air <= 0. && d.jump <= 0. && d.pos.distance(*pos) < 1.8
                        })
                    {
                        return *age < 40.;
                    }
                    (*pos, 4.5, 28, 1)
                }
                Projectile::Barrel { pos, velocity, age } => {
                    *age += DT;
                    *pos += *velocity * DT;
                    if *age < 1. {
                        return true;
                    }
                    (*pos, 8., 40, 2)
                }
                Projectile::Missile {
                    pos,
                    dir,
                    target,
                    pilot,
                    age,
                } => {
                    *age += DT;
                    let victim = &self.drivers[*target];
                    if victim.out || *age > 4. {
                        return false;
                    }
                    let delta = victim.pos - *pos;
                    let turn = dir
                        .angle_to(delta.normalize_or_zero())
                        .clamp(-1.5 * DT, 1.5 * DT);
                    *dir = Vec2::from_angle(turn).rotate(*dir);
                    *pos += *dir * (23. + *age * 20.).min(49.) * DT;
                    if pos.distance(victim.pos) > 2. {
                        return true;
                    }
                    (*pos, 5., 55, if *pilot { 5 } else { 3 })
                }
            };
            self.sounds.push("audio/crash.ogg");
            self.effects.push(Effect::blast(origin, radius));
            for d in self
                .drivers
                .iter_mut()
                .filter(|d| !d.out && d.pos.distance(origin) < radius)
            {
                self.hits[index] += 1;
                let away = (d.pos - origin).try_normalize().unwrap_or(-d.forward());
                d.hit(damage, away * 5. - d.velocity * 0.28, 1.15);
                d.air = 1.;
            }
            false
        });
    }

    pub(super) fn combat(&mut self, controls: [Controls; 4], bots: [bool; 4]) {
        self.collect();
        for i in 0..4 {
            if self.drivers[i].out {
                self.helicopter(i, controls[i], bots[i]);
            } else {
                self.fire(i, controls[i].fire);
            }
        }
        self.ordnance();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_pickup_per_driver_per_row_and_refill_next_lap() {
        let mut r = Race::default();
        r.reset(false);
        for lane in 0..4 {
            r.drivers[0].pos = r.pickups[lane].pos;
            r.drivers[0].progress = 26.;
            r.collect();
        }
        assert_eq!(r.pickups.iter().filter(|b| b.taken).count(), 1);
        assert_eq!(r.drivers[0].weapon, Some(Weapon::Gun));
        r.drivers[0].progress += r.track.length;
        r.collect();
        assert_eq!(r.drivers[0].weapon, Some(Weapon::Seeker));
    }

    #[test]
    fn gun_picks_nearest_car_in_cone_without_trigger() {
        let mut r = Race::default();
        r.drivers[0].weapon = Some(Weapon::Gun);
        r.drivers[0].ammo = 32;
        r.drivers[1].pos = r.drivers[0].pos - Vec2::Y * 14.;
        r.drivers[2].pos = r.drivers[0].pos - Vec2::Y * 9.;
        r.drivers[3].pos = r.drivers[0].pos + Vec2::new(2., -3.);
        r.fire(0, false);
        assert_eq!(r.drivers.each_ref().map(|d| d.hp), [100, 100, 98, 100]);
        assert!(r.drivers[2].skid > 0.);
    }

    #[test]
    fn shotgun_kicks_both_flanks() {
        let mut r = Race::default();
        r.drivers[1].weapon = Some(Weapon::Shotgun);
        r.drivers[1].ammo = 5;
        r.fire(1, true);
        assert!(r.drivers[0].velocity.x < 0. && r.drivers[2].velocity.x > 0.);
        assert_eq!(r.drivers[1].ammo, 4);
    }

    #[test]
    fn barrel_blast_waits_for_landing() {
        let mut r = Race::default();
        r.drivers[0].weapon = Some(Weapon::Barrels);
        r.drivers[0].ammo = 2;
        r.fire(0, true);
        for _ in 0..55 {
            r.ordnance();
        }
        assert_eq!(r.drivers[1].hp, 100);
        for _ in 0..6 {
            r.ordnance();
        }
        assert_eq!(r.drivers[1].hp, 60);
        assert!(r.drivers[1].air > 0.);
    }

    #[test]
    fn pilot_locks_fires_and_reloads() {
        let mut r = Race::default();
        r.drivers[0].out = true;
        r.drivers[0].sight = r.drivers[1].pos;
        let fire = Controls {
            fire: true,
            ..default()
        };
        for _ in 0..89 {
            r.helicopter(0, fire, false);
        }
        assert!(r.shots.is_empty());
        for _ in 0..5 {
            r.helicopter(0, fire, false);
        }
        assert_eq!(r.shots.len(), 1);
        assert!(r.drivers[0].cooldown > 2.);
        for _ in 0..30 {
            r.ordnance();
        }
        assert_eq!(r.drivers[1].hp, 45);
    }

    #[test]
    fn mine_arms_and_can_hit_owner() {
        let mut r = Race::default();
        r.shots.push(Projectile::Mine {
            pos: r.drivers[0].pos,
            age: 0.,
        });
        for _ in 0..59 {
            r.ordnance();
        }
        assert_eq!(r.drivers[0].hp, 100);
        for _ in 0..2 {
            r.ordnance();
        }
        assert_eq!(r.drivers[0].hp, 72);
        assert!(r.drivers[0].air > 0.);
    }

    #[test]
    fn seeker_needs_continuous_lock() {
        let mut r = Race::default();
        r.drivers[0].weapon = Some(Weapon::Seeker);
        r.drivers[0].ammo = 1;
        r.drivers[1].pos = r.drivers[0].pos - Vec2::Y * 12.;
        for _ in 0..90 {
            r.fire(0, true);
        }
        r.drivers[1].pos.x += 9.;
        r.fire(0, true);
        r.drivers[1].pos.x -= 9.;
        for _ in 0..90 {
            r.fire(0, true);
        }
        assert!(r.shots.is_empty());
        for _ in 0..35 {
            r.fire(0, true);
        }
        assert_eq!(r.shots.len(), 1);
    }
}
