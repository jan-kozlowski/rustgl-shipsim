use crate::{
    app::Tick,
    camera::{Camera, Draw},
    math::{M4, V2, V3, Vector},
    model::Model,
    physics_body::{GRAVITY, WATER_DENSITY},
    shader::Shader,
};
use std::{f32, ffi::CString};

pub struct Water {
    shader: Shader,
    mesh: Model,
}

impl Water {
    pub fn new() -> anyhow::Result<Self> {
        let vertex_source = CString::new(include_str!("shaders/water.vert.glsl"))?;
        let fragment_source = CString::new(include_str!("shaders/water.frag.glsl"))?;
        let shader = Shader::new(vertex_source.as_c_str(), fragment_source.as_c_str())?;
        let mesh = Model::from_path("./assets/plane.fbx")?;
        shader.run();

        Ok(Self { shader, mesh })
    }
}

impl Draw for Water {
    fn draw(&self, camera: &Camera) {
        self.shader.run();
        self.shader.set_m4(c"model", &M4::identity());
        self.shader.set_m4(c"view", &camera.view);
        self.shader.set_m4(c"projection", &camera.projection);

        self.mesh.draw(camera);
    }
}

impl Tick for Water {
    fn update(&mut self, delta_time_seconds: f32, uptime_seconds: f32) {
        self.shader.run();
        self.shader.set_f(c"time", uptime_seconds);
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

fn wave_offset(position: &V2, time: f32) -> V3 {
    wave(position, V2::new(1., -1.), 0.1, 5., time)
        + wave(position, V2::new(1., 0.5), 0.5, 10., time)
}

pub fn buoyancy_force(position: &V3, time: f32) -> V3 {
    let depth = wave_offset(&position.xz(), time).y - position.y;
    let v = depth.clamp(0., 1.);
    V3::new(0., WATER_DENSITY * GRAVITY * v, 0.)
}
