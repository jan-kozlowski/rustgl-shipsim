use crate::math::{M4, V3};

pub trait Draw {
    fn draw(&self, camera: &Camera);
}

pub struct Camera {
    pub fov_degrees: f32,
    pub near: f32,
    pub far: f32,
    pub aspect_ratio: f32,
    pub position: V3,
    pub target: V3,
    pub view: M4,
    pub projection: M4,
}

impl Camera {
    pub fn new(width: i32, height: i32) -> Self {
        let position = V3::new(0., 0., 3.);
        let target = V3::default();
        let fov_degrees = 50.0_f32;
        let near = 0.1;
        let far = 1000.;
        let aspect_ratio = width as f32 / (height.max(1) as f32);
        let view = M4::view(&position, &target);
        let projection = M4::camera_projection(fov_degrees.to_radians(), aspect_ratio, near, far);

        Self {
            fov_degrees,
            near,
            far,
            aspect_ratio,
            position,
            target,
            view,
            projection,
        }
    }

    pub fn on_window_resize(&mut self, width: i32, height: i32) {
        self.aspect_ratio = width as f32 / (height.max(1) as f32);
        self.projection = M4::camera_projection(self.fov_degrees.to_radians(), self.aspect_ratio, self.near, self.far);
    }
}
