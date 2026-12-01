use crate::{
    app::Tick,
    asset_store::AssetStore,
    renderer::{Render, Renderer},
    ship::Ship,
    water::Water,
};

pub struct Scene {
    ship: Ship,
    water: Water,
}

impl Scene {
    pub fn new(asset_store: &AssetStore) -> Self {
        let ship = Ship::new(asset_store);
        let water = Water::new(asset_store);

        Self { ship, water }
    }
}

impl Render for Scene {
    fn render(&self, renderer: &mut Renderer) {
        self.water.render(renderer);
        self.ship.render(renderer);
    }
}

impl Tick for Scene {
    fn update(&mut self, delta_time_seconds: f32, uptime_seconds: f32) {
        self.ship.update(delta_time_seconds, uptime_seconds);
        self.water.update(delta_time_seconds, uptime_seconds);
    }
}
