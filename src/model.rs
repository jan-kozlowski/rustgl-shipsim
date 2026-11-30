use crate::camera::{Camera, Draw};
use crate::math::{Transform, V3};
use anyhow::anyhow;
use asset_importer::{Importer, postprocess::PostProcessSteps};
use gl::{
    ARRAY_BUFFER, ELEMENT_ARRAY_BUFFER, FALSE, FLOAT, STATIC_DRAW, TRIANGLES, UNSIGNED_INT,
    types::GLuint,
};
use std::{mem::offset_of, os::raw::c_void};

#[repr(C)]
pub struct Vertex {
    position: V3,
    normal: V3,
    texture_coordinate: [f32; 2],
}

impl Vertex {
    pub fn new(position: V3, normal: V3, texture_coordinate: [f32; 2]) -> Self {
        Self {
            position,
            normal,
            texture_coordinate,
        }
    }
}

pub struct Model {
    pub transform: Transform,
    index_count: usize,
    vao: GLuint,
    vbo: GLuint,
    ebo: GLuint,
}

impl Model {
    pub fn from_path(path: &str) -> anyhow::Result<Self> {
        let imported_scene = Importer::new().import_file_with(path, |import_builder| {
            import_builder
                .with_post_process(PostProcessSteps::TRIANGULATE | PostProcessSteps::GEN_NORMALS)
        })?;

        // only import one mesh
        let mesh = imported_scene
            .meshes()
            .next()
            .ok_or_else(|| anyhow!("Missing mesh"))?;

        let vertices = mesh.vertices();
        let normals = mesh
            .normals()
            .ok_or_else(|| anyhow!("Missing normals"))?;
        let texture_coordinates = mesh.texture_coords(0);

        let vertices = vertices
            .iter()
            .zip(normals.iter())
            .enumerate()
            .map(|(index, (position, normal))| {
                let position = V3::new(position.x, position.y, position.z);
                let normal = V3::new(normal.x, normal.y, normal.z);
                let texture_coordinate = texture_coordinates
                    .as_ref()
                    .map_or([0., 0.], |v| [v[index].x, v[index].y]);
                Vertex::new(position, normal, texture_coordinate)
            })
            .collect::<Vec<_>>();

        let mut indices = Vec::new();
        for face in mesh.faces() {
            indices.extend_from_slice(face.indices());
        }

        Ok(Model::new(&vertices, &indices))
    }

    pub fn plane() -> Self {
        let vertices = [
            Vertex::new(V3::new(10., 0.0, -10.), V3::new(0., 1., 0.), [1., 1.]),
            Vertex::new(V3::new(10., 0., 10.), V3::new(0., 1., 0.), [1., 0.]),
            Vertex::new(V3::new(-10., 0., 10.), V3::new(0., 1., 0.), [0., 0.]),
            Vertex::new(V3::new(-10., 0., -10.), V3::new(0., 1., 0.), [0., 1.]),
        ];
        let indices = [0, 1, 3, 1, 2, 3];
        Model::new(&vertices, &indices)
    }

    fn new(vertices: &[Vertex], indices: &[u32]) -> Self {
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
                size_of_val(vertices) as isize,
                vertices.as_ptr() as *const c_void,
                STATIC_DRAW,
            );

            gl::BindBuffer(ELEMENT_ARRAY_BUFFER, ebo);
            gl::BufferData(
                ELEMENT_ARRAY_BUFFER,
                size_of_val(indices) as isize,
                indices.as_ptr() as *const c_void,
                STATIC_DRAW,
            );

            let stride = size_of::<Vertex>() as i32;
            // vertex positions
            gl::EnableVertexAttribArray(0);
            gl::VertexAttribPointer(
                0,
                3,
                FLOAT,
                FALSE,
                stride,
                offset_of!(Vertex, position) as *const c_void,
            );
            // vertex normals
            gl::EnableVertexAttribArray(1);
            gl::VertexAttribPointer(
                1,
                3,
                FLOAT,
                FALSE,
                stride,
                offset_of!(Vertex, normal) as *const c_void,
            );
            // vertex texture coordinates
            gl::EnableVertexAttribArray(2);
            gl::VertexAttribPointer(
                2,
                2,
                FLOAT,
                FALSE,
                stride,
                offset_of!(Vertex, texture_coordinate) as *const c_void,
            );
        }

        let transform = Transform::default();
        Self {
            transform,
            index_count: indices.len(),
            vao,
            vbo,
            ebo,
        }
    }
}

impl Draw for Model {
    fn draw(&self, camera: &Camera) {
        unsafe {
            gl::BindVertexArray(self.vao);
            gl::DrawElements(
                TRIANGLES,
                self.index_count as i32,
                UNSIGNED_INT,
                std::ptr::null(),
            );
        }
    }
}
