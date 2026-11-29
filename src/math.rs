use std::ops::{Add, AddAssign, Sub, SubAssign};

#[derive(Default)]
pub struct Transform {
    pub translation: V3,
}

pub struct M4 {
    data: [[f32; 4]; 4],
}

impl M4 {
    pub fn identity() -> Self {
        Self {
            data: [
                [1., 0., 0., 0.],
                [0., 1., 0., 0.],
                [0., 0., 1., 0.],
                [0., 0., 0., 1.],
            ],
        }
    }

    pub fn translate(&mut self, v: &V3) {
        self.data[0][3] = v.x;
        self.data[1][3] = v.y;
        self.data[2][3] = v.z;
    }

    pub fn camera_projection(fov_radians: f32, aspect_ratio: f32, near: f32, far: f32) -> Self {
        let tan_half_fov = (fov_radians / 2.).tan();
        let mut data = [[0.; 4]; 4];
        data[0][0] = 1. / (aspect_ratio * tan_half_fov);
        data[1][1] = 1. / tan_half_fov;
        data[2][2] = -(far + near) / (far - near);
        data[2][3] = -(2. * far * near) / (far - near);
        data[3][2] = -1.;
        Self { data }
    }

    pub fn look_at_rotation(position: &V3, target: &V3) -> Self {
        todo!()
    }

    pub fn as_ptr(&self) -> *const f32 {
        self.data.as_ptr().cast()
    }
}

#[repr(C)]
#[derive(Default)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl V3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub fn dot(&self, rhs: &Self) -> f32 {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z
    }

    pub fn length(&self) -> f32 {
        self.dot(self).sqrt()
    }

    pub fn normalize(&mut self) {
        let length = self.length();
        if length > 0. {
            self.x /= length;
            self.y /= length;
            self.z /= length;
        }
    }
}

impl AddAssign for V3 {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
        self.z += rhs.z;
    }
}

impl Add for V3 {
    type Output = Self;

    fn add(mut self, rhs: Self) -> Self::Output {
        self += rhs;
        self
    }
}

impl SubAssign for V3 {
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
        self.z -= rhs.z;
    }
}

impl Sub for V3 {
    type Output = Self;

    fn sub(mut self, rhs: Self) -> Self::Output {
        self -= rhs;
        self
    }
}
