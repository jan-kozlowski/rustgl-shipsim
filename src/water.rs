use crate::{
    camera::{Camera, Draw},
    math::M4,
    model::Model,
    shader::Shader,
    texture::Texture,
};
use gl::TEXTURE0;
use std::ffi::CString;

pub struct Water {
    shader: Shader,
    mesh: Model,
    texture: Texture,
}

impl Water {
    pub fn new() -> anyhow::Result<Self> {
        let vertex_source = CString::new(include_str!("shaders/water.vert.glsl"))?;
        let fragment_source = CString::new(include_str!("shaders/water.frag.glsl"))?;
        let shader = Shader::new(vertex_source.as_c_str(), fragment_source.as_c_str())?;
        let mesh = Model::plane();

        let texture = Texture::new("./assets/water.jpg")?;
        shader.run();
        shader.set_i(c"water_texture", 0);

        Ok(Self {
            shader,
            mesh,
            texture,
        })
    }
}

impl Draw for Water {
    fn draw(&self, camera: &Camera) {
        self.shader.run();
        self.texture.bind(TEXTURE0);

        self.shader.set_m4(c"model", &M4::identity());
        self.shader.set_m4(c"view", &camera.view);
        self.shader.set_m4(c"projection", &camera.projection);

        self.mesh.draw(camera);
    }
}
