//! Dynamic boxes constrained to the XZ plane. The caller controls heading and
//! elevation. Jolt integrates translational motion and resolves body contacts.
use glam::{Quat, Vec2, Vec3};
use oxijolt::{Activation, AllowedDofs, BodyId, BodySettings, PhysicsWorld, Shape, WorldSettings};

pub struct PlanarWorld(PhysicsWorld);

pub struct Body(BodyId);

#[derive(Clone, Copy, Default)]
pub struct Motion {
    pub position: Vec2,
    pub velocity: Vec2,
    /// Clockwise radians from -Z.
    pub heading: f32,
    pub elevation: f32,
}

impl Default for PlanarWorld {
    fn default() -> Self {
        let settings = WorldSettings::default()
            .gravity((Vec3::NEG_Y * 22.).into())
            .worker_threads(1);
        Self(PhysicsWorld::new(settings).expect("valid Jolt world settings"))
    }
}

impl PlanarWorld {
    pub fn add_box(&mut self, size: Vec3, mass: f32) -> Body {
        let shape = Shape::new_box((size * 0.5).into()).expect("valid box dimensions");
        let settings = BodySettings::new_dynamic()
            .mass(mass)
            .friction(0.25)
            .restitution(0.42)
            .linear_damping(0.0)
            .allowed_dofs(AllowedDofs::TRANSLATION_X | AllowedDofs::TRANSLATION_Z);
        Body(
            self.0
                .create_body(&shape, &settings)
                .expect("create dynamic box"),
        )
    }

    pub fn set_motion(&mut self, id: &Body, motion: Motion) {
        let mut b = self.0.body_mut(id.0).expect("live body");
        let p = motion.position;
        b.set_position_and_rotation(
            Vec3::new(p.x, motion.elevation, p.y).into(),
            Quat::from_rotation_y(-motion.heading).into(),
            Activation::Activate,
        )
        .expect("finite body pose");
        let v = motion.velocity;
        b.set_linear_velocity(Vec3::new(v.x, 0., v.y).into())
            .expect("finite velocity");
    }

    pub fn step(&mut self, dt: f32) {
        let report = self.0.step(dt).expect("valid fixed step");
        assert!(report.is_complete(), "Jolt contact buffer exhausted");
    }

    pub fn read_motion(&self, id: &Body) -> (Vec2, Vec2) {
        let b = self.0.body(id.0).expect("live body");
        let p = b.position();
        let v = b.linear_velocity();
        (Vec2::new(p.x, p.z), Vec2::new(v.x, v.z))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn side_impact_transfers_momentum() {
        let mut world = PlanarWorld::default();
        let a = world.add_box(Vec3::ONE, 1000.);
        let b = world.add_box(Vec3::ONE, 1000.);
        world.set_motion(
            &a,
            Motion {
                velocity: Vec2::X * 5.,
                ..Motion::default()
            },
        );
        world.set_motion(
            &b,
            Motion {
                position: Vec2::X * 1.1,
                ..Motion::default()
            },
        );
        for _ in 0..10 {
            world.step(1. / 60.);
        }
        assert!(world.read_motion(&b).1.x > 2.);
    }
}

#[test]
fn native_suspension_acceleration_baseline() {
    use oxijolt::{DriverInput, ObjectLayer, VehicleCollisionTester, WheeledVehicleSettings};
    let mut world = PhysicsWorld::new(WorldSettings::default().worker_threads(1)).unwrap();
    world
        .create_body(
            &Shape::new_box(Vec3::new(20., 1., 100.).into()).unwrap(),
            &BodySettings::new_static().position(Vec3::NEG_Y.into()),
        )
        .unwrap();
    let id = world
        .create_body(
            &Shape::new_box(Vec3::new(0.9, 0.3, 1.9).into()).unwrap(),
            &BodySettings::new_dynamic()
                .mass(1060.)
                .position(Vec3::Y.into())
                .allow_sleeping(false),
        )
        .unwrap();
    let car = world
        .create_wheeled_vehicle(
            id,
            &WheeledVehicleSettings::car(
                Vec3::new(0.9, -0.1, 1.4).into(),
                0.35,
                VehicleCollisionTester::ray(ObjectLayer::MOVING),
            ),
        )
        .unwrap();
    for _ in 0..240 {
        world
            .vehicle_mut(car)
            .unwrap()
            .set_driver_input(DriverInput {
                forward: 1.,
                ..Default::default()
            })
            .unwrap();
        assert!(world.step(1. / 60.).unwrap().is_complete());
    }
    let distance = world.body(id).unwrap().position().z;
    println!("Native Jolt distance after 4 s: {distance:.1} m");
    assert!(distance > 1.);
}

impl PlanarWorld {
    /// Release a wreck with all six degrees of freedom into the same world.
    pub fn wreck(&mut self, position: Vec3, velocity: Vec3, rotation: Quat, spin: Vec3) -> Body {
        let shape = Shape::new_box(Vec3::new(0.95, 0.5, 1.9).into()).unwrap();
        let settings = BodySettings::new_dynamic()
            .mass(1000.)
            .position(position.into())
            .rotation(rotation.into())
            .linear_velocity(velocity.into())
            .angular_velocity(spin.into());
        Body(self.0.create_body(&shape, &settings).unwrap())
    }
    pub fn pose(&self, id: &Body) -> (Vec3, Quat) {
        let body = self.0.body(id.0).unwrap();
        (body.position().into(), body.rotation().into())
    }
    pub fn remove(&mut self, id: Body) {
        self.0.remove_body(id.0).unwrap();
    }
}
