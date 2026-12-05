use std::ops::{Add, AddAssign, Mul, MulAssign, Sub, SubAssign};

#[derive(Default)]
pub struct Transform {
    pub position: V3,
    pub rotation: Quat,
}

pub struct M4 {
    data: [[f32; 4]; 4],
}

impl M4 {
    pub fn new(x: f32) -> Self {
        Self {
            data: [
                [x, 0., 0., 0.],
                [0., x, 0., 0.],
                [0., 0., x, 0.],
                [0., 0., 0., x],
            ],
        }
    }

    pub fn identity() -> Self {
        Self::new(1.)
    }

    pub fn from_quat(quat: &Quat) -> Self {
        let (x, y, z, w) = (quat.x, quat.y, quat.z, quat.w);
        Self {
            data: [
                [
                    1. - 2. * (y * y + z * z),
                    2. * (x * y - w * z),
                    2. * (x * z + w * y),
                    0.,
                ],
                [
                    2. * (x * y + w * z),
                    1. - 2. * (x * x + z * z),
                    2. * (y * z - w * x),
                    0.,
                ],
                [
                    2. * (x * z - w * y),
                    2. * (y * z + w * x),
                    1. - 2. * (x * x + y * y),
                    0.,
                ],
                [0., 0., 0., 1.],
            ],
        }
    }

    pub fn model(transform: &Transform) -> Self {
        Self::position(&transform.position) * Self::from_quat(&transform.rotation)
    }

    pub fn projection(fov_radians: f32, aspect_ratio: f32, near: f32, far: f32) -> Self {
        let tan_half_fov = (fov_radians / 2.).tan();
        let mut data = [[0.; 4]; 4];
        data[0][0] = 1. / (aspect_ratio * tan_half_fov);
        data[1][1] = 1. / tan_half_fov;
        data[2][2] = -(far + near) / (far - near);
        data[2][3] = -(2. * far * near) / (far - near);
        data[3][2] = -1.;
        Self { data }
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

    pub fn as_ptr(&self) -> *const f32 {
        self.data.as_ptr().cast()
    }

    pub fn rotation_x(angle: f32) -> Self {
        let (s, c) = angle.sin_cos();
        let mut m = Self::identity();
        m.data[1][1] = c;
        m.data[1][2] = -s;
        m.data[2][1] = s;
        m.data[2][2] = c;
        m
    }

    pub fn rotation_y(angle: f32) -> Self {
        let (s, c) = angle.sin_cos();
        let mut m = Self::identity();
        m.data[0][0] = c;
        m.data[0][2] = s;
        m.data[2][0] = -s;
        m.data[2][2] = c;
        m
    }

    pub fn rotation_z(angle: f32) -> Self {
        let (s, c) = angle.sin_cos();
        let mut m = Self::identity();
        m.data[0][0] = c;
        m.data[0][1] = -s;
        m.data[1][0] = s;
        m.data[1][1] = c;
        m
    }

    pub fn position(v: &V3) -> Self {
        let mut m = Self::identity();
        m.data[0][3] = v.x;
        m.data[1][3] = v.y;
        m.data[2][3] = v.z;
        m
    }
}

impl Mul for M4 {
    type Output = M4;

    fn mul(self, rhs: Self) -> Self::Output {
        let data = std::array::from_fn(|row| {
            std::array::from_fn(|col| (0..4).map(|k| self.data[row][k] * rhs.data[k][col]).sum())
        });

        Self::Output { data }
    }
}

pub trait Vector: Copy + Mul<f32, Output = Self> + Sub<Output = Self> {
    fn dot(&self, rhs: &Self) -> f32;

    fn length(&self) -> f32 {
        self.dot(self).sqrt()
    }

    fn normalize(self) -> Self {
        let length = self.length();
        if length > 0. {
            self * (1. / length)
        } else {
            self
        }
    }

    fn direction(&self, rhs: &Self) -> Self {
        let d = *self - *rhs;
        d.normalize()
    }
}

#[repr(C)]
#[derive(Default, Clone, Copy, Debug)]
pub struct V2 {
    pub x: f32,
    pub y: f32,
}

impl Vector for V2 {
    fn dot(&self, rhs: &Self) -> f32 {
        self.x * rhs.x + self.y * rhs.y
    }
}

impl V2 {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

impl MulAssign<f32> for V2 {
    fn mul_assign(&mut self, rhs: f32) {
        self.x *= rhs;
        self.y *= rhs;
    }
}

impl Mul<f32> for V2 {
    type Output = Self;

    fn mul(mut self, rhs: f32) -> Self::Output {
        self *= rhs;
        self
    }
}

impl AddAssign for V2 {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl Add for V2 {
    type Output = Self;

    fn add(mut self, rhs: Self) -> Self::Output {
        self += rhs;
        self
    }
}

impl SubAssign for V2 {
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

impl Sub for V2 {
    type Output = Self;

    fn sub(mut self, rhs: Self) -> Self::Output {
        self -= rhs;
        self
    }
}

#[repr(C)]
#[derive(Default, Clone, Copy, Debug)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl V3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub fn xz(&self) -> V2 {
        V2::new(self.x, self.z)
    }

    pub fn cross(&self, rhs: &Self) -> Self {
        Self::new(
            self.y * rhs.z - self.z * rhs.y,
            self.z * rhs.x - self.x * rhs.z,
            self.x * rhs.y - self.y * rhs.x,
        )
    }

    pub fn right(&self) -> Self {
        Self::new(0., 1., 0.).cross(self).normalize()
    }

    pub fn up(&self) -> Self {
        self.cross(&self.right()).normalize()
    }

    pub fn local_to_world(&self, model: &M4) -> V3 {
        V3::new(
            model.data[0][0] * self.x
                + model.data[0][1] * self.y
                + model.data[0][2] * self.z
                + model.data[0][3],
            model.data[1][0] * self.x
                + model.data[1][1] * self.y
                + model.data[1][2] * self.z
                + model.data[1][3],
            model.data[2][0] * self.x
                + model.data[2][1] * self.y
                + model.data[2][2] * self.z
                + model.data[2][3],
        )
    }
}

impl Vector for V3 {
    fn dot(&self, rhs: &Self) -> f32 {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z
    }
}

impl MulAssign<f32> for V3 {
    fn mul_assign(&mut self, rhs: f32) {
        self.x *= rhs;
        self.y *= rhs;
        self.z *= rhs;
    }
}

impl Mul<f32> for V3 {
    type Output = Self;

    fn mul(mut self, rhs: f32) -> Self::Output {
        self *= rhs;
        self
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

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Quat {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Default for Quat {
    fn default() -> Self {
        Self {
            x: 0.,
            y: 0.,
            z: 0.,
            w: 1.,
        }
    }
}

impl Quat {
    pub fn new(rotation: V3) -> Self {
        Self {
            x: rotation.x,
            y: rotation.y,
            z: rotation.z,
            w: 0.,
        }
    }

    pub fn from_axis_angle(axis: V3, angle: f32) -> Self {
        let (s, c) = (angle * 0.5).sin_cos();
        Self {
            x: axis.x * s,
            y: axis.y * s,
            z: axis.z * s,
            w: c,
        }
    }

    pub fn normalize(mut self) -> Self {
        let length = (self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w).sqrt();
        if length > 0. {
            self.x /= length;
            self.y /= length;
            self.z /= length;
            self.w /= length;
        }
        self
    }
}

impl MulAssign for Quat {
    fn mul_assign(&mut self, rhs: Self) {
        let (x, y, z, w) = (self.x, self.y, self.z, self.w);
        self.x = w * rhs.x + x * rhs.w + y * rhs.z - z * rhs.y;
        self.y = w * rhs.y - x * rhs.z + y * rhs.w + z * rhs.x;
        self.z = w * rhs.z + x * rhs.y - y * rhs.x + z * rhs.w;
        self.w = w * rhs.w - x * rhs.x - y * rhs.y - z * rhs.z;
    }
}

impl Mul for Quat {
    type Output = Self;

    fn mul(mut self, rhs: Self) -> Self::Output {
        self *= rhs;
        self
    }
}

impl AddAssign for Quat {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
        self.z += rhs.z;
        self.w += rhs.w;
    }
}

impl Add for Quat {
    type Output = Self;

    fn add(mut self, rhs: Self) -> Self::Output {
        self += rhs;
        self
    }
}
