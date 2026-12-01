use anyhow::Ok;
use gl::{COLOR_BUFFER_BIT, DEPTH_BUFFER_BIT, DEPTH_TEST};

use crate::{
    app::Tick,
    camera::{Camera, Draw},
    ship::Ship,
    water::Water,
};

pub struct Scene {
    ship: Ship,
    water: Water,
}

impl Scene {
    pub fn new() -> anyhow::Result<Self> {
        unsafe {
            gl::Enable(DEPTH_TEST);
        }

        let ship = Ship::new()?;
        let water = Water::new()?;

        Ok(Self { ship, water })
    }
}

impl Draw for Scene {
    fn draw(&self, camera: &Camera) {
        unsafe {
            gl::ClearColor(0.2, 0.2, 0.2, 1.);
            gl::Clear(COLOR_BUFFER_BIT | DEPTH_BUFFER_BIT);

            self.ship.draw(camera);
            self.water.draw(camera);

            gl::Flush();
        }
    }
}

impl Tick for Scene {
    fn update(&mut self, delta_time_seconds: f32, uptime_seconds: f32) {
        self.ship.update(delta_time_seconds, uptime_seconds);
        self.water.update(delta_time_seconds, uptime_seconds);
    }
}
