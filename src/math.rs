use std::ops::{Add, AddAssign, Mul, MulAssign, Sub, SubAssign};

pub struct Mat4 {
    data: [f32; 16],
}

impl Mat4 {
    pub const IDENTITY: Mat4 = Self {
        data: [
            1.0, 0.0, 0.0, 0.0, //
            0.0, 1.0, 0.0, 0.0, //
            0.0, 0.0, 1.0, 0.0, //
            0.0, 0.0, 0.0, 1.0,
        ],
    };

    pub fn new(data: [f32; 16]) -> Self {
        Self { data }
    }
}

#[inline(always)]
pub const fn index(i: usize, j: usize) -> usize {
    i + 4 * j
}

impl MulAssign for Mat4 {
    fn mul_assign(&mut self, rhs: Self) {
        for i in 0..4 {
            for j in 0..4 {
                let mut s = self.data[index(i, 0)] * rhs.data[index(0, j)];
                for k in 1..4 {
                    s += self.data[index(i, k)] * rhs.data[index(k, j)];
                }
                self.data[index(i, j)] = s;
            }
        }
    }
}

impl Mul for Mat4 {
    type Output = Self;

    fn mul(mut self, rhs: Self) -> Self::Output {
        self *= rhs;
        self
    }
}

pub struct V3 {
    x: f32,
    y: f32,
    z: f32,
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
