use crate::camera::{Camera, Draw};

pub struct Ship {}

impl Ship {
    pub fn new() -> Self {
        Self {}
    }
}

impl Draw for Ship {
    fn draw(&self, camera: &Camera) {}
}
