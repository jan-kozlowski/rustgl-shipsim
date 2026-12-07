use crate::math::{Quat, Transform, V3};

pub const GRAVITY: f32 = 9.81;
pub const WATER_DENSITY: f32 = 1000.;

pub struct PhysicsBody {
    pub transform: Transform,
    linear_velocity: V3,
    angular_velocity: V3,
    pub mass: f32,
    force: V3,
    torque: V3,
    inertia: V3,
}

impl PhysicsBody {
    pub fn new(
        transform: Transform,
        linear_velocity: V3,
        angular_velocity: V3,
        dimensions: V3,
        mass: f32,
    ) -> Self {
        let x2 = dimensions.x * dimensions.x;
        let y2 = dimensions.y * dimensions.y;
        let z2 = dimensions.z * dimensions.z;

        let inertia = V3::new(y2 + z2, x2 + z2, x2 + y2) * (mass / 12.);
        Self {
            transform,
            linear_velocity,
            angular_velocity,
            inertia,
            mass,
            force: V3::default(),
            torque: V3::default(),
        }
    }

    pub fn solve_physics(&mut self, delta_time_seconds: f32) {
        let gravity = V3::new(0., -GRAVITY * self.mass, 0.);
        self.force += gravity;

        let acceleration = self.force * (1. / self.mass);
        let torque = self.transform.rotation.conjugate().rotate(self.torque);
        let angular_acceleration = V3::new(
            torque.x / self.inertia.x,
            torque.y / self.inertia.y,
            torque.z / self.inertia.z,
        );
        self.linear_velocity += acceleration * delta_time_seconds;
        self.angular_velocity += angular_acceleration * delta_time_seconds;

        self.transform.position += self.linear_velocity * delta_time_seconds;
        let rotation = self.transform.rotation.rotate(self.angular_velocity);
        self.transform.rotation = (self.transform.rotation
            + Quat::new(rotation * (delta_time_seconds * 0.5)) * self.transform.rotation)
            .normalize();

        let damping = 0.85f32;
        let frame_damping = damping.powf(delta_time_seconds);
        self.linear_velocity *= frame_damping;
        self.angular_velocity *= frame_damping;

        self.force = V3::default();
        self.torque = V3::default();
    }

    pub fn add_force_at_point(&mut self, point: &V3, force: V3) {
        let local_position = *point - self.transform.position;
        self.force += force;
        self.torque += local_position.cross(&force);
    }

    pub fn point_velocity(&self, point: &V3) -> V3 {
        self.linear_velocity
            + self
                .transform
                .rotation
                .rotate(self.angular_velocity)
                .cross(&(*point - self.transform.position))
    }
}
