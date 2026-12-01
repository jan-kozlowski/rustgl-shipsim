use crate::{
    app::Tick,
    camera::{Camera, Draw},
    math::{M4, V3},
    model::Model,
    shader::Shader,
    texture::Texture,
};
use gl::TEXTURE0;
use std::ffi::CString;

pub struct Ship {
    model: Model,
    shader: Shader,
    texture: Texture,
    buoyancy_force_points: [V3; 4],
}

impl Ship {
    pub fn new() -> anyhow::Result<Self> {
        let vertex_source = CString::new(include_str!("shaders/ship.vert.glsl"))?;
        let fragment_source = CString::new(include_str!("shaders/ship.frag.glsl"))?;
        let shader = Shader::new(vertex_source.as_c_str(), fragment_source.as_c_str())?;

        let texture = Texture::new("./assets/color_atlas.png")?;
        shader.run();
        shader.set_i(c"color_texture", 0);

        let model = Model::from_path("./assets/ship.fbx")?;

        let buoyancy_force_points = [
            V3::new(2.15473, 0., 1.13055),
            V3::new(2.15473, 0., -1.13055),
            V3::new(-3.49735, 0., 0.230779),
            V3::new(-3.49735, 0., -0.230779),
        ];

        Ok(Self {
            model,
            shader,
            texture,
            buoyancy_force_points,
        })
    }
}

impl Draw for Ship {
    fn draw(&self, camera: &Camera) {
        self.shader.run();
        self.texture.bind(TEXTURE0);

        self.shader.set_m4(c"model", &M4::identity());
        self.shader.set_m4(c"view", &camera.view);
        self.shader.set_m4(c"projection", &camera.projection);

        self.model.draw(camera);
    }
}

impl Tick for Ship {
    fn update(&mut self, delta_time_seconds: f32, uptime_seconds: f32) {
        for position in &mut self.buoyancy_force_points {
            let water_immersion = position.y - wave_height(position.x, position.z, uptime_seconds);
            let delta_height = delta_time_seconds * buoyancy_force(water_immersion);
            position.y += delta_height;
            println!("position: {:?}, force: {}", position, delta_height);
        }
    }
}

fn sin_normal(x: f32) -> f32 {
    x.sin() * 0.5 + 0.5
}

fn wave_height(x: f32, z: f32, t: f32) -> f32 {
    0.30 * sin_normal(0.50 * x + 1.2 * t)
        + 0.20 * sin_normal(0.80 * z + 0.9 * t)
        + 0.10 * sin_normal(1.30 * (x + z) + 1.7 * t)
}

fn buoyancy_force(water_immersion: f32) -> f32 {
    // TODO
    let d = 1.;
    let v = water_immersion.max(0.);
    d * gravity() * v
}

fn gravity() -> f32 {
    9.81
}
