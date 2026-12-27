use crate::{
    app::Tick,
    asset_store::{AssetStore, AssetType},
    material::Material,
    math::{M4, V2, V3, Vector},
    model::Model,
    physics_body::{GRAVITY, WATER_DENSITY},
    renderer::{Render, RenderRequest, Renderer},
};
use std::{f32, rc::Rc};

pub struct Water {
    plane: Rc<Model>,
    material: Rc<Material>,
}

impl Water {
    pub fn new(asset_store: &AssetStore) -> Self {
        let (plane, material) = asset_store.load(AssetType::Water);
        Self { plane, material }
    }
}

impl Render for Water {
    fn render(&self, renderer: &mut Renderer, _: f32) {
        let model = M4::identity();

        renderer.draw(RenderRequest {
            vao: self.plane.vao,
            index_count: self.plane.index_count,
            model,
            material: Rc::clone(&self.material),
        });
    }
}

impl Tick for Water {
    fn update(&mut self, _: f32, uptime_seconds: f32) {
        self.material.shader.run();
        self.material.shader.set_f(c"time", uptime_seconds);
    }
}

fn wave(position: &V2, direction: V2, steepness: f32, wave_length: f32, time: f32) -> V3 {
    let k = 2. * f32::consts::PI / wave_length;
    let c = (GRAVITY / k).sqrt();
    let d = direction.normalize();
    let f = k * (d.dot(position) - c * time);
    let a = steepness / k;

    V3::new(d.x * a * f.cos(), a * f.sin(), d.y * a * f.cos())
}

pub fn wave_offset(position: &V2, time: f32) -> V3 {
    wave(position, V2::new(1., -1.), 0.1, 5., time)
        + wave(position, V2::new(1., -0.5), 0.4, 10., time)
        + wave(position, V2::new(-1., -1.), 0.3, 20., time)
}

pub fn buoyancy_force(position: &V3, time: f32, sphere_radius: f32) -> V3 {
    let depth = (wave_offset(&position.xz(), time).y - position.y + sphere_radius)
        .clamp(0., 2. * sphere_radius);
    let v = f32::consts::PI * depth.powf(2.) * (sphere_radius - depth / 3.);
    V3::new(0., WATER_DENSITY * GRAVITY * v, 0.)
}
