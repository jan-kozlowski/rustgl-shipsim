use crate::{
    app::Tick,
    asset_store::AssetStore,
    math::{Quat, Transform, V3},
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
        let ship1 = Ship::large(
            Transform {
                position: V3::new(0., 0., 0.),
                rotation: Quat::default(),
            },
            asset_store,
        );
        let ship2 = Ship::small(
            Transform {
                position: V3::new(-12., 0., -10.),
                rotation: Quat::from_axis_angle(V3::new(0., 1., 0.), 50_f32.to_radians()),
            },
            asset_store,
        );
        let ship3 = Ship::large(
            Transform {
                position: V3::new(5., 0., -15.),
                rotation: Quat::from_axis_angle(V3::new(0., 1., 0.), 90_f32.to_radians()),
            },
            asset_store,
        );
        let ship4 = Ship::small(
            Transform {
                position: V3::new(12., 0., 10.),
                rotation: Quat::from_axis_angle(V3::new(0., 1., 0.), 90_f32.to_radians()),
            },
            asset_store,
        );
        let ship5 = Ship::small(
            Transform {
                position: V3::new(20., 0., -5.),
                rotation: Quat::from_axis_angle(V3::new(0., 1., 0.), 90_f32.to_radians()),
            },
            asset_store,
        );

        let ships = vec![ship1, ship2, ship3, ship4, ship5];
        let water = Water::new(asset_store);

        Self { ships, water }
    }
}

impl Render for Scene {
    fn render(&self, renderer: &mut Renderer, uptime_seconds: f32) {
        self.water.render(renderer, uptime_seconds);
        self.ships
            .iter()
            .for_each(|ship| ship.render(renderer, uptime_seconds));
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
