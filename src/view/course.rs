use super::*;
use crate::track::{EDGE, LANES, Sample, Surface, Track};
use bevy::{asset::RenderAssetUsages, render::render_resource::PrimitiveTopology};

// Batch the road markings, kerbs, deck and water into one vertex-coloured mesh.
#[derive(Default)]
struct Course {
    vertices: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
}

const WHITE: u32 = 0xf6f1db;
const RED: u32 = 0xe73c31;
const INK: u32 = 0x202c3b;
const GOLD: u32 = 0xffc333;

impl Course {
    fn quad(&mut self, corners: [Vec3; 4], color: u32) {
        let c = rgb(color).to_linear().to_f32_array();
        for index in [0, 1, 2, 0, 2, 3] {
            self.vertices.push(corners[index].to_array());
            self.colors.push(c);
        }
    }

    fn flat(&mut self, centre: Vec3, w: f32, h: f32, color: u32) {
        let x = Vec3::X * w * 0.5;
        let z = Vec3::Z * h * 0.5;
        self.quad(
            [
                centre - x + z,
                centre + x + z,
                centre + x - z,
                centre - x - z,
            ],
            color,
        );
    }

    fn strip(&mut self, a: Sample, b: Sample, lo: f32, hi: f32, y: f32, color: u32) {
        self.quad(
            [
                xyz(a.lane(lo * a.width / EDGE), y + a.height),
                xyz(a.lane(hi * a.width / EDGE), y + a.height),
                xyz(b.lane(hi * b.width / EDGE), y + b.height),
                xyz(b.lane(lo * b.width / EDGE), y + b.height),
            ],
            color,
        );
    }

    fn build(mut self, track: &Track) -> Mesh {
        self.flat(Vec3::new(60., -3., 0.), 600., 600., 0x209ea4);
        for i in 1..1600 {
            let x = (i * 89 % 239) as f32 - 50.;
            let z = (i * 137 % 233) as f32 - 130.;
            self.flat(
                Vec3::new(x, -2.98, z),
                1. + (i % 4) as f32,
                0.12,
                if i % 3 == 0 { 0x81dacf } else { 0x39b6b3 },
            );
        }
        let points = &track.points;
        for (i, &a) in points.iter().enumerate() {
            let b = points[(i + 1) % points.len()];
            let road = match track.surface(a.distance) {
                Surface::Tarmac => 0x414954,
                Surface::Gravel => 0xc18a57,
                Surface::Ice => 0x8dd4ec,
            };
            self.strip(a, b, -EDGE, EDGE, 0., road);
            if track.high && (140..144).contains(&i) {
                self.strip(a, b, -6., 6., 0.035, if i % 2 == 0 { GOLD } else { INK });
            }
            if track.high && (200..219).contains(&i) {
                for side in [-1., 1.] {
                    let x = side * 7.9;
                    self.quad(
                        [
                            xyz(a.lane(x), a.height),
                            xyz(b.lane(x), b.height),
                            xyz(b.lane(x), b.height + 4.),
                            xyz(a.lane(x), a.height + 4.),
                        ],
                        INK,
                    );
                }
                if i % 4 == 0 {
                    self.strip(a, b, -8., 8., 4., GOLD);
                }
            }
            for s in [-1., 1.] {
                let x = EDGE * s;
                let kerb = if i % 2 == 0 { RED } else { WHITE };
                self.strip(a, b, x.min(x * 0.92), x.max(x * 0.92), 0.025, kerb);
                self.strip(a, b, x * 0.9 - 0.09, x * 0.9 + 0.09, 0.025, WHITE);
                self.quad(
                    [
                        xyz(a.lane(s * a.width), a.height),
                        xyz(b.lane(s * b.width), b.height),
                        xyz(b.lane(s * b.width), -3.),
                        xyz(a.lane(s * a.width), -3.),
                    ],
                    if i % 4 == 0 { 0x354352 } else { 0x526372 },
                );
                self.strip(a, b, s * 6.92 - 0.06, s * 6.92 + 0.06, 0.025, GOLD);
                if i % 8 == 4 {
                    let p = a.lane(0.74 * a.width * s);
                    let left = a.dir.perp() * 0.5;
                    for k in [-1., 1.] {
                        let corner = p + left * k;
                        self.quad(
                            [
                                xyz(corner, 0.04 + a.height),
                                xyz(corner + a.dir * 0.4, 0.04 + a.height),
                                xyz(p + a.dir * 0.85, 0.04 + a.height),
                                xyz(p + a.dir * 0.45, 0.04 + a.height),
                            ],
                            WHITE,
                        );
                    }
                }
            }
            if i % 4 == 1 && a.distance > 6. && a.distance < track.length - 6. {
                for lane in [-3.5, 0., 3.5] {
                    self.strip(a, b, lane - 0.065, lane + 0.065, 0.02, 0x899091);
                }
            }
        }
        if track.high {
            let (a, b) = track.shortcut();
            let side = (b - a).normalize().perp();
            for (w, y, c) in [(2.4, 0.06, GOLD), (2.15, 0.07, INK)] {
                self.quad(
                    [
                        xyz(a - side * w, y),
                        xyz(a + side * w, y),
                        xyz(b + side * w, y),
                        xyz(b - side * w, y),
                    ],
                    c,
                );
            }
        }
        for i in 0..28 {
            for j in 0..3 {
                self.flat(
                    Vec3::new(i as f32 * 0.5 - 6.75, 0.04, -3.3 - j as f32 * 0.5),
                    0.5,
                    0.5,
                    if (i + j) % 2 == 0 { WHITE } else { INK },
                );
            }
        }
        for lane in LANES {
            for s in [-1., 1.] {
                self.flat(Vec3::new(lane + s * 1.35, 0.04, 0.), 0.11, 4.7, WHITE);
                self.flat(Vec3::new(lane + s * 1.05, 0.04, -2.3), 0.6, 0.11, WHITE);
            }
            self.flat(Vec3::new(lane, 0.04, 2.3), 2.7, 0.11, WHITE);
        }
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.vertices)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_computed_flat_normals()
    }
}

pub(super) fn spawn(
    commands: &mut Commands,
    assets: &AssetServer,
    meshes: &mut Assets<Mesh>,
    mats: &mut Assets<StandardMaterial>,
    track: &Track,
) {
    let root = commands
        .spawn((
            Actor::Circuit(track.high),
            Transform::default(),
            Visibility::Hidden,
        ))
        .id();
    commands.spawn((
        ChildOf(root),
        Mesh3d(meshes.add(Course::default().build(track))),
        MeshMaterial3d(mats.add(StandardMaterial {
            cull_mode: None,
            double_sided: true,
            perceptual_roughness: 0.94,
            ..default()
        })),
    ));
    let island = meshes.add(Cylinder::new(1., 1.).mesh().resolution(10));
    let stone = mats.add(rgb(0x687378));
    let sand = mats.add(rgb(0xe4be77));
    let grass = mats.add(rgb(0x7bb546));
    // Low islands and a trackside paddock leave open water around the bends.
    for i in 0..49 {
        let side = if i % 2 == 0 { 1. } else { -1. };
        let s = track.at(i as f32 * track.length / 49.);
        let p = s.lane((15. + (i % 4) as f32 * 1.7) * side);
        if track.on_cut(p)
            || track.on_cut(p + Vec2::Y * 5.)
            || track.on_cut(p - Vec2::Y * 5.)
            || track.project(p, 0.).1 < 14.
            || p.length() < 25.
        {
            continue;
        }
        let size = 4. + (i % 3) as f32;
        for (radius, y, h, mat) in [
            (size, -2.1, 2., &stone),
            (size * 0.96, -1.05, 0.5, &sand),
            (size * 0.85, -0.75, 0.3, &grass),
        ] {
            commands.spawn((
                ChildOf(root),
                Mesh3d(island.clone()),
                MeshMaterial3d(mat.clone()),
                Transform::from_translation(xyz(p, y)).with_scale(Vec3::new(radius, h, radius)),
            ));
        }
        for k in 0..3 {
            let offset = Vec2::from_angle(k as f32 * 2.1 + i as f32) * 2.1;
            let name = if (i + k) % 3 == 0 {
                "treeSmall"
            } else {
                "treeLarge"
            };
            model(
                root,
                commands,
                assets,
                name,
                xyz(p + offset, -0.6),
                0.,
                3. + ((k + i) % 3) as f32 * 0.6,
            );
        }
    }
    let deck = meshes.add(Cuboid::new(10., 3., 41.));
    for side in [-1., 1.] {
        commands.spawn((
            ChildOf(root),
            Mesh3d(deck.clone()),
            MeshMaterial3d(stone.clone()),
            Transform::from_xyz(13.45 * side, -1.6, 0.),
        ));
        // The lobby looks across the grid from this side. Leave the pit exit open.
        if side < 0. {
            for i in 0..14 {
                let name = if i % 2 == 0 {
                    "barrierRed"
                } else {
                    "barrierWhite"
                };
                model(
                    root,
                    commands,
                    assets,
                    name,
                    Vec3::new(-10., -0.1, i as f32 * 2.85 - 19.),
                    -FRAC_PI_2,
                    10.,
                );
            }
            continue;
        }
        for i in 0..5 {
            let z = i as f32 * 8. - 16.;
            let name = if i % 2 == 0 {
                "grandStandCovered"
            } else {
                "pitsGarage"
            };
            model(
                root,
                commands,
                assets,
                name,
                Vec3::new(13.5 * side, -0.08, z),
                -side * FRAC_PI_2,
                7.8,
            );
        }
        for i in 0..11 {
            let name = match i % 3 {
                0 => "flagCheckers",
                1 => "flagRed",
                _ => "flagGreen",
            };
            model(
                root,
                commands,
                assets,
                name,
                Vec3::new(8.7 * side, 0., i as f32 * 3.8 - 19.),
                0.,
                3.6,
            );
        }
    }
}

// Most kit scenes have a common export translation. Buildings also have a corner pivot.
fn model(
    root: Entity,
    commands: &mut Commands,
    assets: &AssetServer,
    name: &str,
    pos: Vec3,
    yaw: f32,
    scale: f32,
) {
    let mut correction = Vec3::new(0.35, 0.01, 0.65);
    if matches!(name, "pitsGarage" | "grandStandCovered") {
        correction += Vec3::new(-0.5, 0., 0.5);
    }
    let rot = Quat::from_rotation_y(yaw);
    commands.spawn((
        ChildOf(root),
        kit(assets, name),
        Transform::from_translation(pos + rot * correction * scale)
            .with_scale(Vec3::splat(scale))
            .with_rotation(rot),
    ));
}
