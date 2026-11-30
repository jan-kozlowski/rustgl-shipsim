use std::ops::{Add, AddAssign, Mul, Sub, SubAssign};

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

    pub fn as_ptr(&self) -> *const f32 {
        self.data.as_ptr().cast()
    }

    pub fn view(position: &V3, target: &V3) -> Self {
        let direction = position.direction(target);
        let right = direction.right();
        let up = direction.up();

        let lhs = Self {
            data: [
                [right.x, right.y, right.z, 0.],
                [up.x, up.y, up.z, 0.],
                [direction.x, direction.y, direction.z, 0.],
                [0., 0., 0., 1.],
            ],
        };
        let rhs = {
            let mut m = Self::identity();
            m.data[0][3] = -position.x;
            m.data[1][3] = -position.y;
            m.data[2][3] = -position.z;
            m
        };
        lhs * rhs
    }
}

impl Mul for M4 {
    type Output = M4;

    fn mul(self, rhs: Self) -> Self::Output {
        let mut data = [[0.; 4]; 4];
        for row in 0..4 {
            for col in 0..4 {
                data[row][col] = self.data[row][0] * rhs.data[0][col]
                    + self.data[row][1] * rhs.data[1][col]
                    + self.data[row][2] * rhs.data[2][col]
                    + self.data[row][3] * rhs.data[3][col];
            }
        }
        Self::Output { data }
    }
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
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

    pub fn cross(&self, rhs: &Self) -> Self {
        Self::new(
            self.y * rhs.z - self.z * rhs.y,
            self.z * rhs.x - self.x * rhs.z,
            self.x * rhs.y - self.y * rhs.x,
        )
    }

    pub fn length(&self) -> f32 {
        self.dot(self).sqrt()
    }

    pub fn normalize(mut self) -> Self {
        let length = self.length();
        if length > 0. {
            self.x /= length;
            self.y /= length;
            self.z /= length;
        }
        self
    }

    pub fn direction(&self, rhs: &Self) -> Self {
        self.sub(*rhs).normalize()
    }

    pub fn right(&self) -> Self {
        Self::new(0., 1., 0.).cross(self).normalize()
    }

    pub fn up(&self) -> Self {
        self.cross(&self.right()).normalize()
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
