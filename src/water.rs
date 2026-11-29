use std::ffi::CString;

use gl::{FALSE, TEXTURE0, TRUE};

use crate::{
    math::{M4, V3},
    mesh::Mesh,
    scene::Draw,
    shader::Shader,
    texture::Texture,
};

pub struct Water {
    shader: Shader,
    mesh: Mesh,
    texture: Texture,
}

impl Water {
    pub fn new() -> anyhow::Result<Self> {
        let vertex_source = CString::new(include_str!("shaders/water.vert.glsl"))?;
        let fragment_source = CString::new(include_str!("shaders/water.frag.glsl"))?;
        let shader = Shader::new(vertex_source.as_c_str(), fragment_source.as_c_str())?;

        let mesh = Mesh::new();

        let texture = Texture::new("./water.jpg")?;
        shader.run();
        shader.set_i(c"water_texture", 0);

        let model = M4::identity();
        shader.set_m4(c"model", model);

        let mut view = M4::identity();
        view.translate(&V3::new(0., 0., -3.));
        shader.set_m4(c"view", view);

        let projection = M4::camera_projection(45.0_f32.to_radians(), 1920. / 1080., 0.1, 100.);
        shader.set_m4(c"projection", projection);

        Ok(Self {
            shader,
            mesh,
            texture,
        })
    }
}

impl Draw for Water {
    fn draw(&mut self) {
        self.shader.run();
        self.texture.bind(TEXTURE0);
        self.mesh.draw();
    }
}
