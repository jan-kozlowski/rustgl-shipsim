use crate::scene::Draw;

pub struct Ship {}

impl Ship {
    pub fn new() -> Self {
        Self {}
    }
}

impl Draw for Ship {
    fn draw(&mut self) {}
}
