use std::ffi::CString;

use gl::TEXTURE0;

use crate::{mesh::Mesh, scene::Draw, shader::Shader, texture::Texture};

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

        unsafe {
            let texture = Texture::new("./water.jpg")?;
            shader.run();
            let name = c"water_texture".as_ptr();
            gl::Uniform1i(gl::GetUniformLocation(shader.id, name), 0);

            Ok(Self {
                shader,
                mesh,
                texture,
            })
        }
    }
}

impl Draw for Water {
    fn draw(&mut self) {
        self.shader.run();
        self.texture.bind(TEXTURE0);
        self.mesh.draw();
    }
}
