use crate::{
    app::Tick,
    camera::{Camera, Draw},
    math::M4,
    model::Model,
    shader::Shader,
};
use std::ffi::CString;

pub struct Water {
    shader: Shader,
    mesh: Model,
}

impl Water {
    pub fn new() -> anyhow::Result<Self> {
        let vertex_source = CString::new(include_str!("shaders/water.vert.glsl"))?;
        let fragment_source = CString::new(include_str!("shaders/water.frag.glsl"))?;
        let shader = Shader::new(vertex_source.as_c_str(), fragment_source.as_c_str())?;
        let mesh = Model::from_path("./assets/plane_2.fbx")?;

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
        println!("time: {}", uptime_seconds);
        self.shader.set_f(c"time", uptime_seconds);
    }
}
