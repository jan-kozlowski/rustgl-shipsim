use anyhow::Ok;
use gl::{COLOR_BUFFER_BIT, DEPTH_BUFFER_BIT, DEPTH_TEST};

use crate::{ship::Ship, water::Water};

pub trait Draw {
    fn draw(&mut self);
}

pub struct Scene {
    ship: Ship,
    water: Water,
}

impl Scene {
    pub fn new() -> anyhow::Result<Self> {
        let ship = Ship::new();
        let water = Water::new()?;

        Ok(Self { ship, water })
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
