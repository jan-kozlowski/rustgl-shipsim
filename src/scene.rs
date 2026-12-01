use crate::{
    app::Tick,
    asset_store::AssetStore,
    math::{Transform, V3},
    renderer::{Render, Renderer},
    ship::Ship,
    water::Water,
};

pub struct Scene {
    ships: Vec<Ship>,
    water: Water,
}

impl Scene {
    pub fn new(asset_store: &AssetStore) -> Self {
        let ship1 = Ship::large(Transform::default(), asset_store);
        let mut transform = Transform::default();
        transform.position += V3::new(5., 0., 5.);
        let ship2 = Ship::small(transform, asset_store);

        let ships = vec![ship1, ship2];
        let water = Water::new(asset_store);

        Self { ships, water }
    }
}

impl Render for Scene {
    fn render(&self, renderer: &mut Renderer) {
        self.water.render(renderer);
        self.ships.iter().for_each(|ship| ship.render(renderer));
    }
}

impl Tick for Scene {
    fn update(&mut self, delta_time_seconds: f32, uptime_seconds: f32) {
        self.water.update(delta_time_seconds, uptime_seconds);
        self.ships
            .iter_mut()
            .for_each(|ship| ship.update(delta_time_seconds, uptime_seconds));
    }
}
