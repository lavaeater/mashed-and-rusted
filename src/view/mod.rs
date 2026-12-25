mod course;

use crate::race::{Phase, Projectile, Race};
use bevy::{
    camera::ScalingMode, gltf::GltfAssetLabel, prelude::*, world_serialization::WorldAssetRoot,
};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const PAINT: [u32; 4] = [0xff5457, 0xffac37, 0x52e897, 0xe3f4ff];

pub fn rgb(hex: u32) -> Color {
    Color::srgb_u8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

fn xyz(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}

fn kit(assets: &AssetServer, name: &str) -> WorldAssetRoot {
    let path = format!("kenney_racing-kit/Models/GLTF format/{name}.glb");
    WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(path)))
}

// This kit stores the original palette as linear values. Use explicit paint
// colours for the named materials so the cars stay readable at racing distance.
pub fn palette(
    parts: Query<
        (
            &bevy::gltf::GltfMaterialName,
            &MeshMaterial3d<StandardMaterial>,
        ),
        Added<bevy::gltf::GltfMaterialName>,
    >,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (name, handle) in &parts {
        let color = match name.0.as_str() {
            "red" => 0xf11928,
            "carTire" | "road" => 0x232839,
            "pylon" => 0xff8804,
            "grass" => 0x12b664,
            "glass" => 0x244970,
            "bark" => 0x87523b,
            _ => continue,
        };
        if let Some(mut material) = materials.get_mut(&handle.0) {
            material.base_color = rgb(color);
        }
    }
}

#[derive(Component)]
pub enum Actor {
    Circuit(bool),
    Mount(usize, f32),
    Prop(usize),
    Car(usize),
    Copter(usize),
    Crate(usize),
}

pub fn setup(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    race: Res<Race>,
) {
    commands.spawn((
        Camera3d::default(),
        Projection::Orthographic(OrthographicProjection::default_3d()),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 4150.,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(-16., 23., -10.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.insert_resource(GlobalAmbientLight {
        brightness: 350.,
        color: rgb(0xdce9ff),
        ..default()
    });
    course::spawn(&mut commands, &assets, &mut meshes, &mut mats, &race.track);
    course::spawn(
        &mut commands,
        &assets,
        &mut meshes,
        &mut mats,
        &crate::track::Track::load(!race.track.high),
    );
    let cube = meshes.add(Cuboid::default());
    let black = mats.add(rgb(0x182338));
    let gold = mats.add(rgb(0xffb400));
    let white = mats.add(Color::WHITE);
    commands.insert_resource(OrdnanceMeshes {
        cylinder: meshes.add(Cylinder::new(0.5, 1.).mesh().resolution(12)),
        black: black.clone(),
        red: mats.add(rgb(0xf23015)),
        white: white.clone(),
    });
    let cone = meshes.add(Cone::new(0.5, 1.25));
    let orange = mats.add(rgb(0xff6214));
    for i in 0..24 {
        commands.spawn((
            Actor::Prop(i),
            Mesh3d(cone.clone()),
            MeshMaterial3d(orange.clone()),
            Visibility::Hidden,
        ));
    }
    let names = [
        "raceCarRed",
        "raceCarOrange",
        "raceCarGreen",
        "raceCarWhite",
    ];
    for (i, name) in names.into_iter().enumerate() {
        commands
            .spawn((Actor::Car(i), Transform::default(), Visibility::default()))
            .with_children(|c| {
                let scale = 2.92;
                c.spawn((
                    kit(&assets, name),
                    Transform::from_translation(Vec3::new(-0.35, 0.055, -0.66) * scale)
                        .with_rotation(Quat::from_rotation_y(PI))
                        .with_scale(Vec3::splat(scale)),
                ));
            });
        for sign in [-1., 1.] {
            commands
                .spawn((
                    Actor::Mount(i, sign),
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(black.clone()),
                    Visibility::Hidden,
                ))
                .with_children(|c| {
                    c.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(gold.clone()),
                        Transform::from_xyz(0., 0., -0.4).with_scale(Vec3::new(1.1, 1.1, 0.17)),
                    ));
                });
        }
        let paint = mats.add(rgb(PAINT[i]));
        commands
            .spawn((Actor::Copter(i), Transform::default(), Visibility::Hidden))
            .with_children(|c| {
                for (p, size, mat) in [
                    ((0., 0., 0.), (1.05, 0.9, 1.9), &paint),
                    ((0., 0.12, -0.67), (1.08, 0.53, 0.65), &black),
                    ((0., 0., 1.7), (0.23, 0.22, 2.), &paint),
                    ((0., 0.28, 2.6), (0.16, 0.72, 0.3), &black),
                    ((0., 0.55, 0.), (0.17, 0.38, 0.17), &black),
                    ((-0.58, -0.49, 0.), (0.16, 0.18, 1.92), &black),
                    ((0.58, -0.49, 0.), (0.16, 0.18, 1.92), &black),
                ] {
                    c.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(mat.clone()),
                        Transform::from_translation(p.into()).with_scale(size.into()),
                    ));
                }
            });
    }
    for i in 0..8 {
        commands
            .spawn((Actor::Crate(i), Transform::default(), Visibility::Hidden))
            .with_children(|c| {
                for (p, size, mat) in [
                    ((0., 0., 0.), (1.45, 1.45, 1.45), &gold),
                    ((0., 0., 0.), (1.48, 0.34, 1.48), &black),
                    ((0., 0.73, 0.), (1.2, 0.06, 1.2), &black),
                    ((0., 0.78, 0.), (0.24, 0.06, 0.91), &white),
                    ((0., 0.78, 0.), (0.91, 0.06, 0.24), &white),
                ] {
                    c.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(mat.clone()),
                        Transform::from_translation(p.into()).with_scale(size.into()),
                    ));
                }
            });
    }
}

fn frame(race: &Race, camera: &mut Transform, projection: &mut Projection, dt: f32) {
    let (focus, eye, width, height) = if race.phase == Phase::Lobby {
        (
            Vec3::new(2.8, 0.5, -2.8),
            Vec3::new(-17., 15., -18.),
            22.,
            11.,
        )
    } else {
        let right = race.chase.perp();
        let mut min = Vec2::splat(f32::INFINITY);
        let mut max = -min;
        for d in race.drivers.iter().filter(|d| !d.out) {
            let p = Vec2::new(d.pos.dot(right), d.pos.dot(-race.chase));
            min = min.min(p);
            max = max.max(p);
        }
        let (centre, span) = if let Some(i) = race.leader() {
            (
                right.rotate((min + max) * 0.5)
                    + race.chase * (2. + race.drivers[i].velocity.length() * 0.1),
                max - min,
            )
        } else {
            (race.drivers[0].pos, Vec2::ZERO)
        };
        (
            xyz(centre, race.track.elevation(centre)),
            xyz(-race.chase * 28., 34.),
            (span.x + 16.).max(32.),
            (span.y * 1.12 + 19.).max(26.),
        )
    };
    // Ease the framing change when a trailing driver drops out.
    let blend = if matches!(race.phase, Phase::Lobby | Phase::Countdown) {
        1.
    } else {
        1. - (-12. * dt).exp()
    };
    let pos = camera.translation.lerp(focus + eye, blend);
    *camera = Transform::from_translation(pos).looking_at(pos - eye, Vec3::Y);
    if let Projection::Orthographic(p) = projection {
        let (width, height) = match p.scaling_mode {
            ScalingMode::AutoMin {
                min_width,
                min_height,
            } => (
                min_width + (width - min_width) * blend,
                min_height + (height - min_height) * blend,
            ),
            _ => (width, height),
        };
        p.scaling_mode = ScalingMode::AutoMin {
            min_width: width,
            min_height: height,
        };
    }
}

pub fn update(
    race: Res<Race>,
    time: Res<Time>,
    mut gizmos: Gizmos,
    mut actors: Query<(&Actor, &mut Transform, &mut Visibility)>,
    camera: Single<(&mut Transform, &mut Projection), (With<Camera3d>, Without<Actor>)>,
) {
    let (mut cam, mut projection) = camera.into_inner();
    frame(&race, &mut cam, &mut projection, time.delta_secs());
    let t = time.elapsed_secs();
    cam.translation += Vec3::new((t * 76.).sin(), (t * 94.).cos(), 0.) * race.shake;
    let horizontal = |pos| Isometry3d::new(pos, Quat::from_rotation_x(-FRAC_PI_2));
    for (actor, mut transform, mut vis) in &mut actors {
        *vis = Visibility::Visible;
        match *actor {
            Actor::Circuit(high) => {
                if high != race.track.high {
                    *vis = Visibility::Hidden;
                }
            }
            Actor::Mount(i, sign) => {
                use crate::race::Weapon;
                let d = &race.drivers[i];
                if d.out || d.weapon.is_none() {
                    *vis = Visibility::Hidden;
                    continue;
                }
                let (yaw, width, len) = match d.weapon.unwrap() {
                    Weapon::Gun => (0., 0.19, 1.5),
                    Weapon::Shotgun => (sign * 1.89, 0.29, 1.2),
                    Weapon::Seeker => (0., 0.37, 1.75),
                    Weapon::Barrels | Weapon::Mines => (PI, 0.45, 0.75),
                };
                let rot = Quat::from_rotation_y(-d.heading)
                    * Quat::from_rotation_z(d.air * TAU + d.lean.x);
                transform.translation = xyz(d.pos, d.height())
                    + rot * Vec3::new(sign * 0.72, 0.86, if yaw == PI { 1. } else { 0. });
                transform.rotation = rot * Quat::from_rotation_y(-yaw);
                transform.scale = Vec3::new(width, width, len);
            }
            Actor::Prop(i) => {
                if let Some(Some(p)) = race.props.get(i) {
                    transform.translation = xyz(*p, race.track.elevation(*p) + 0.62);
                } else {
                    *vis = Visibility::Hidden;
                }
            }
            Actor::Car(i) => {
                if let Some((pos, rot)) = race.wreck_pose(i) {
                    transform.translation = pos - rot * Vec3::Y * 0.5;
                    transform.rotation = rot;
                    continue;
                }
                let d = &race.drivers[i];
                if d.out {
                    *vis = Visibility::Hidden;
                    continue;
                }
                let pos = xyz(d.pos, d.height() + 0.02);
                transform.translation = pos;
                transform.rotation = Quat::from_rotation_y(-d.heading)
                    * Quat::from_rotation_z(d.air * TAU + d.lean.x)
                    * Quat::from_rotation_x(d.lean.y);
                if race.phase != Phase::Lobby {
                    let f = xyz(d.forward(), 0.);
                    let side = xyz(d.forward().perp(), 0.);
                    let colour = rgb(PAINT[i]);
                    let tip = pos + f * 2.85 + Vec3::Y * 0.2;
                    for sign in [-1., 1.] {
                        gizmos.line(tip, tip - f * 0.68 + side * sign * 0.56, colour);
                        if d.boost > 0. {
                            let exhaust = pos - f * 1.8 + side * sign * 0.6 + Vec3::Y * 0.3;
                            gizmos.line(exhaust, exhaust - f * 1.4, rgb(0xffae24));
                        }
                    }
                }
            }
            Actor::Copter(i) => {
                let d = &race.drivers[i];
                if !d.out || race.phase != Phase::Racing {
                    *vis = Visibility::Hidden;
                    continue;
                }
                let centre = xyz(d.sight, race.track.elevation(d.sight) + 0.25);
                let paint = rgb(PAINT[i]);
                let body = xyz(d.copter_pos(i), race.track.elevation(d.copter_pos(i)) + 5.);
                transform.rotation =
                    Quat::from_rotation_y(-Vec2::NEG_Y.angle_to(d.sight - d.copter_pos(i)));
                transform.translation = body;
                let rotor = body + Vec3::Y * 0.8;
                let blade = xyz(Vec2::from_angle(t * 31.), 0.) * 2.;
                gizmos.line(rotor - blade, rotor + blade, Color::BLACK);
                gizmos.circle(horizontal(centre), 2.1, paint);
                for axis in [Vec3::X, Vec3::Z] {
                    gizmos.line(centre - axis * 2.6, centre + axis * 2.6, paint);
                }
            }
            Actor::Crate(i) => {
                if let Some(b) = race.pickups.get(i)
                    && !b.taken
                {
                    transform.translation = xyz(
                        b.pos,
                        race.track.elevation(b.pos) + 1.15 + 0.2 * (t * 3.).sin(),
                    );
                    transform.rotation = Quat::from_rotation_y(t * 1.6);
                } else {
                    *vis = Visibility::Hidden;
                }
            }
        }
    }
    for (i, d) in race.drivers.iter().enumerate() {
        if let Some(j) = d.lock.target {
            let frac = (d.lock.time / d.lock_duration()).min(1.);
            let pos = xyz(
                race.drivers[j].pos,
                race.track.elevation(race.drivers[j].pos) + 1.4,
            );
            let c = if frac >= 1. {
                rgb(0xff2424)
            } else {
                rgb(PAINT[i])
            };
            gizmos.circle(horizontal(pos), 3.7 - frac * 1.45, c);
            for axis in [Vec3::X, Vec3::Z, -Vec3::X, -Vec3::Z] {
                gizmos.line(pos + axis * 2., pos + axis * 2.7, c);
            }
        }
    }
    if let Phase::Winner(i) = race.phase {
        let origin = xyz(race.drivers[i].pos, race.drivers[i].road);
        for k in 0..110 {
            let u = (t * 0.49 + k as f32 * 0.723).fract();
            let p = origin
                + xyz(
                    Vec2::from_angle(k as f32 * 2.39) * (1. + u * 9.),
                    u * (24. - 24. * u),
                );
            gizmos.line(p, p + Vec3::new(0.15, 0.28, 0.12), rgb(PAINT[k % 4]));
        }
    }
    for e in &race.effects {
        if let Some(end) = e.end {
            gizmos.line(
                xyz(e.pos, race.track.elevation(e.pos) + 1.),
                xyz(end, race.track.elevation(end) + 1.),
                rgb(0xffdc5d),
            );
        } else {
            let age = 0.38 - e.life;
            let size = e.radius * (1. - e.life / 0.4);
            for k in 0..9 {
                let ray = Vec2::from_angle(k as f32 * 2.4);
                let p = xyz(
                    e.pos + ray * age * 10.,
                    race.track.elevation(e.pos) + 0.4 + age * (5. + (k % 4) as f32)
                        - 12. * age * age,
                );
                gizmos.cube(
                    Transform::from_translation(p)
                        .with_scale(Vec3::splat(e.life * 0.65))
                        .with_rotation(Quat::from_rotation_x(age * 17.)),
                    if k % 2 == 0 {
                        rgb(0xff6214)
                    } else {
                        rgb(0x262231)
                    },
                );
            }
            gizmos.circle(
                horizontal(xyz(e.pos, race.track.elevation(e.pos) + 0.24)),
                size,
                rgb(0xff9833),
            );
            for i in 0..14 {
                let v = xyz(Vec2::from_angle(i as f32 * TAU / 14.), (i % 3) as f32 * 0.4);
                gizmos.line(
                    xyz(e.pos, race.track.elevation(e.pos) + 0.5) + v * size * 0.55,
                    xyz(e.pos, race.track.elevation(e.pos) + 0.5) + v * size,
                    rgb(0xffda49),
                );
            }
        }
    }
}

#[derive(Resource)]
pub struct OrdnanceMeshes {
    cylinder: Handle<Mesh>,
    black: Handle<StandardMaterial>,
    white: Handle<StandardMaterial>,
    red: Handle<StandardMaterial>,
}

// Reuse the same cylinder mesh for bomb casings, bands and warheads. Only
// allocate entities when the number of simultaneous projectiles grows.
pub fn ordnance(
    mut commands: Commands,
    race: Res<Race>,
    models: Res<OrdnanceMeshes>,
    mut pieces: Local<Vec<Entity>>,
    mut gizmos: Gizmos,
) {
    let mut used = 0;
    let mut cylinder =
        |pos: Vec3, axis: Vec3, width: f32, length: f32, mat: &Handle<StandardMaterial>| {
            let tf = Transform::from_translation(pos)
                .with_rotation(Quat::from_rotation_arc(Vec3::Y, axis))
                .with_scale(Vec3::new(width, length, width));
            if used == pieces.len() {
                pieces.push(commands.spawn(Mesh3d(models.cylinder.clone())).id());
            }
            commands.entity(pieces[used]).insert((
                tf,
                MeshMaterial3d(mat.clone()),
                Visibility::Visible,
            ));
            used += 1;
        };
    let ground = |pos| {
        Isometry3d::new(
            xyz(pos, race.track.elevation(pos) + 0.12),
            Quat::from_rotation_x(-FRAC_PI_2),
        )
    };
    for shot in &race.shots {
        match shot {
            Projectile::Mine { pos, age } => {
                let armed = *age >= 1.;
                cylinder(
                    xyz(*pos, race.track.elevation(*pos) + 0.2),
                    Vec3::Y,
                    1.3,
                    0.36,
                    &models.black,
                );
                cylinder(
                    xyz(*pos, race.track.elevation(*pos) + 0.43),
                    Vec3::Y,
                    0.78,
                    0.15,
                    if armed { &models.red } else { &models.white },
                );
                gizmos.circle(
                    ground(*pos),
                    0.9,
                    if armed { rgb(0xff3522) } else { Color::WHITE },
                );
            }
            Projectile::Barrel { pos, age, .. } => {
                let p = xyz(
                    *pos,
                    race.track.elevation(*pos) + 0.9 + 24. * age * (1. - age),
                );
                let axis = Quat::from_rotation_x(age * TAU) * Vec3::Y;
                cylinder(p, axis, 1.35, 1.85, &models.red);
                for sign in [-1., 1.] {
                    cylinder(p + axis * 0.52 * sign, axis, 1.4, 0.22, &models.black);
                }
                gizmos.circle(ground(*pos), 1.6, rgb(0xff4116));
            }
            Projectile::Missile { pos, dir, .. } => {
                let axis = xyz(*dir, 0.).normalize();
                let nose = xyz(*pos, race.track.elevation(*pos) + 1.);
                cylinder(nose - axis * 0.7, axis, 0.44, 1.4, &models.white);
                cylinder(nose, axis, 0.46, 0.42, &models.red);
                for k in 0..7 {
                    let t = k as f32;
                    gizmos
                        .sphere(
                            nose - axis * (2. + t * 0.58) + Vec3::Y * t * 0.08,
                            0.1 + t * 0.06,
                            Color::srgba(1., 0.86, 0.65, 0.7 - t * 0.09),
                        )
                        .resolution(6);
                }
                gizmos.line(nose - axis * 1.4, nose - axis * 2.7, rgb(0xff7926));
            }
        }
    }
    for &piece in &pieces[used..] {
        commands.entity(piece).insert(Visibility::Hidden);
    }
}

#[derive(Default)]
pub struct Rubber(Vec<(Vec3, Vec3, f32, u32)>);
pub fn trails(race: Res<Race>, time: Res<Time>, mut marks: Local<Rubber>, mut g: Gizmos) {
    use crate::track::Surface;
    if race.phase != Phase::Racing {
        marks.0.clear();
        return;
    }
    let dt = time.delta_secs();
    for d in &race.drivers {
        let surface = race.track.surface(d.progress);
        if d.out || d.air > 0. || d.jump > 0. || d.velocity.length() < 5. {
            continue;
        }
        let sliding = d.drift > 0.1 || d.skid > 0. || d.velocity.dot(d.forward().perp()).abs() > 3.;
        if !sliding && surface == Surface::Tarmac {
            continue;
        }
        for sign in [-1., 1.] {
            let p = xyz(
                d.pos - d.forward() * 1.3 + d.forward().perp() * sign * 0.86,
                0.07 + d.road,
            );
            let tint = match surface {
                Surface::Tarmac => 0xb3bbca,
                Surface::Gravel => 0xd99c59,
                Surface::Ice => 0xb5f3ff,
            };
            marks.0.push((p, p - xyz(d.velocity, 0.) * dt, 1., tint));
        }
    }
    marks.0.retain_mut(|(p, q, life, tint)| {
        *life -= dt;
        if *life > 0. {
            g.line(*p, *q, rgb(0x303443).with_alpha(*life));
        }
        if *life > 0.65 {
            let v = *p + Vec3::Y * (1. - *life) * 2.;
            g.sphere(
                v,
                (1. - *life) * 0.8,
                rgb(*tint).with_alpha((*life - 0.65) * 1.5),
            )
            .resolution(5);
        }
        *life > 0.
    });
}
