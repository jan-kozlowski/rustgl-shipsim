use anyhow::Ok;
use gl::{COLOR_BUFFER_BIT, DEPTH_BUFFER_BIT, DEPTH_TEST};

use crate::{math::V3, ship::Ship, water::Water};

pub trait Draw {
    fn draw(&mut self);
}

pub struct Scene {
    ship: Ship,
    water: Water,
    camera_position: V3
}

impl Scene {
    pub fn new() -> anyhow::Result<Self> {
        let ship = Ship::new();
        let water = Water::new()?;
        let camera_position = V3::new(0., 0., 3.);


        Ok(Self { ship, water, camera_position })
    }
}

impl Draw for Scene {
    fn draw(&mut self) {
        unsafe {
            gl::ClearColor(0.2, 0.2, 0.2, 1.);
            gl::Clear(COLOR_BUFFER_BIT | DEPTH_BUFFER_BIT);
            gl::Enable(DEPTH_TEST);

            self.ship.draw();
            self.water.draw();

            gl::Flush();
        }
    }
}
