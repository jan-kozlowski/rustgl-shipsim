use crate::math::{Transform, V3};

pub const GRAVITY: f32 = 9.81;

pub struct PhysicsBody {
    velocity: V3,
    angular_velocity: V3,
    mass: f32,
}

impl PhysicsBody {
    pub fn new(velocity: V3, angular_velocity: V3, mass: f32) -> Self {
        Self {
            velocity,
            angular_velocity,
            mass,
        }
    }

    pub fn solve_physics(&mut self, delta_time_seconds: f32) -> Transform {
        let gravity_force = V3::new(0., -GRAVITY * self.mass, 0.);
        self.velocity += gravity_force;

        Transform {
            position: self.velocity * delta_time_seconds,
            rotation: self.angular_velocity * delta_time_seconds,
        }
    }
}
