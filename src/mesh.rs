use std::os::raw::c_void;

use gl::{
    ARRAY_BUFFER, ELEMENT_ARRAY_BUFFER, FALSE, FLOAT, STATIC_DRAW, TRIANGLES, UNSIGNED_INT,
    types::GLuint,
};

use crate::{
    camera::{Camera, Draw},
    math::{Transform, V3},
};

pub struct Mesh {
    pub transform: Transform,
    vao: GLuint,
    vbo: GLuint,
    ebo: GLuint,
}

impl Mesh {
    pub fn new() -> Self {
        let transform = Transform::default();

        let vertices = [
            (V3::new(1., 0.0, 1.), (1.0_f32, 1.0_f32)),
            (V3::new(1., -1., 0.), (1., 0.)),
            (V3::new(-1., -1., 0.), (0., 0.)),
            (V3::new(-1., 0.0, 1.), (0., 1.)),
        ];
        let indices = [0, 1, 3, 1, 2, 3];
        let mut vao = 0;
        let mut vbo = 0;
        let mut ebo = 0;
        unsafe {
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
        }

        Self {
            transform,
            vao,
            vbo,
            ebo,
        }
    }
}

impl Draw for Mesh {
    fn draw(&self, camera: &Camera) {
        unsafe {
            gl::BindVertexArray(self.vao);
            gl::DrawElements(TRIANGLES, 6, UNSIGNED_INT, std::ptr::null());
        }
    }
}
