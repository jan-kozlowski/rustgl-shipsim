use crate::ship::Ship;

pub trait Draw {
    fn draw(&mut self);
}

pub struct Scene {
    ship: Ship,
}

impl Scene {
    pub fn new() -> Self {
        let ship = Ship::new();

        Self { ship }
    }
}

impl Draw for Scene {
    fn draw(&mut self) {
        self.ship.draw();
    }
}
