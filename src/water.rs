use std::{ffi::CString, os::raw::c_void};

use gl::{
    ARRAY_BUFFER, ELEMENT_ARRAY_BUFFER, FALSE, FLOAT, STATIC_DRAW, TEXTURE0, TRIANGLES,
    UNSIGNED_INT, types::GLuint,
};

use crate::{math::V3, scene::Draw, shader::Shader, texture::Texture};

pub struct Water {
    shader: Shader,
    vbo: GLuint,
    vao: GLuint,
    texture: Texture,
}

impl Water {
    pub fn new() -> anyhow::Result<Self> {
        let vertex_source = CString::new(include_str!("shaders/water.vert.glsl"))?;
        let fragment_source = CString::new(include_str!("shaders/water.frag.glsl"))?;
        let shader = Shader::new(vertex_source.as_c_str(), fragment_source.as_c_str())?;

        let vertices = [
            (V3::new(0.5, 0.5, 0.), (1.0_f32, 1.0_f32)),
            (V3::new(0.5, -0.5, 0.), (1., 0.)),
            (V3::new(-0.5, -0.5, 0.), (0., 0.)),
            (V3::new(-0.5, 0.5, 0.), (0., 1.)),
        ];
        let indices = [0, 1, 3, 1, 2, 3];
        unsafe {
            let mut vbo = 0;
            let mut vao = 0;
            let mut ebo = 0;
            gl::GenVertexArrays(1, &mut vao);
            gl::GenBuffers(1, &mut vbo);
            gl::GenBuffers(1, &mut ebo);

            gl::BindVertexArray(vao);

            gl::BindBuffer(ARRAY_BUFFER, vbo);
            gl::BufferData(
                ARRAY_BUFFER,
                size_of_val(&vertices) as isize,
                vertices.as_ptr() as *const c_void,
                STATIC_DRAW,
            );

            gl::BindBuffer(ELEMENT_ARRAY_BUFFER, ebo);
            gl::BufferData(
                ELEMENT_ARRAY_BUFFER,
                size_of_val(&indices) as isize,
                indices.as_ptr() as *const c_void,
                STATIC_DRAW,
            );

            let stride = 5 * size_of::<f32>() as i32;
            // position
            gl::VertexAttribPointer(0, 3, FLOAT, FALSE, stride, std::ptr::null());
            gl::EnableVertexAttribArray(0);
            // texture coord
            gl::VertexAttribPointer(
                1,
                2,
                FLOAT,
                FALSE,
                stride,
                (3 * size_of::<f32>()) as *const c_void,
            );
            gl::EnableVertexAttribArray(1);

            let texture = Texture::new("./water.jpg")?;
            shader.run();
            let name = c"water_texture".as_ptr();
            gl::Uniform1i(gl::GetUniformLocation(shader.id, name), 0);

            Ok(Self {
                shader,
                vbo,
                vao,
                texture,
            })
        }
    }
}

impl Draw for Water {
    fn draw(&mut self) {
        self.shader.run();
        unsafe {
            self.texture.bind(TEXTURE0);

            gl::BindVertexArray(self.vao);
            gl::DrawElements(TRIANGLES, 6, UNSIGNED_INT, std::ptr::null());
        }
    }
}
