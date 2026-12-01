use crate::math::{Transform, V3};

pub const GRAVITY: f32 = 9.81;
pub const WATER_DENSITY: f32 = 1000.;

pub struct PhysicsBody {
    pub transform: Transform,
    velocity: V3,
    angular_velocity: V3,
    mass: f32,
}

impl PhysicsBody {
    pub fn new(transform: Transform, velocity: V3, angular_velocity: V3, mass: f32) -> Self {
        Self {
            transform,
            velocity,
            angular_velocity,
            mass,
        }
    }

    pub fn solve_physics(&mut self, delta_time_seconds: f32) {
        let gravity_force = V3::new(0., -GRAVITY * self.mass, 0.);

        self.transform.position += self.velocity * delta_time_seconds;
        self.transform.rotation += self.angular_velocity * delta_time_seconds;
    }

    pub fn add_force_at_point(&mut self, point: &V3, force: V3) {}
}
