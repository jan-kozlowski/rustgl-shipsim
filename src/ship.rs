use crate::{
    camera::{Camera, Draw},
    math::M4,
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
}

impl Ship {
    pub fn new() -> anyhow::Result<Self> {
        let vertex_source = CString::new(include_str!("shaders/water.vert.glsl"))?;
        let fragment_source = CString::new(include_str!("shaders/water.frag.glsl"))?;
        let shader = Shader::new(vertex_source.as_c_str(), fragment_source.as_c_str())?;

        let texture = Texture::new("./assets/Atlas_Pirate.png")?;
        shader.run();
        shader.set_i(c"water_texture", 0);

        let model = Model::from_path("./assets/ship.fbx")?;

        Ok(Self {
            model,
            shader,
            texture,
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
