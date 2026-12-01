use std::{ffi::CString, rc::Rc};

use anyhow::Ok;
use gl::{
    COLOR_BUFFER_BIT, DEPTH_BUFFER_BIT, DEPTH_TEST, TEXTURE0, TRIANGLES, UNSIGNED_INT,
    types::GLuint,
};

use crate::{
    camera::Camera,
    material::Material,
    math::{M4, V3},
    model::Model,
    scene::Scene,
    shader::ShaderProgram,
};

pub trait Render {
    fn render(&self, renderer: &mut Renderer);
}

pub struct RenderRequest {
    pub vao: GLuint,
    pub index_count: usize,
    pub model: M4,
    pub material: Rc<Material>,
}

pub struct Renderer {
    requests: Vec<RenderRequest>,
    debug_requests: Vec<V3>,
    debug_material: Rc<Material>,
    debug_sphere: Model,
}

impl Renderer {
    pub fn new() -> anyhow::Result<Self> {
        let vertex_source = CString::new(include_str!("shaders/debug.vert.glsl"))?;
        let fragment_source = CString::new(include_str!("shaders/debug.frag.glsl"))?;
        let debug_shader = Rc::new(ShaderProgram::new(
            vertex_source.as_c_str(),
            fragment_source.as_c_str(),
        )?);
        let debug_sphere = Model::from_path("./assets/debug_sphere.fbx")?;

        Ok(Self {
            requests: Vec::new(),
            debug_requests: Vec::new(),
            debug_material: Rc::new(Material::new(debug_shader, None)),
            debug_sphere,
        })
    }

    pub fn render_scene(&mut self, scene: &Scene, camera: &Camera) {
        unsafe {
            gl::Enable(DEPTH_TEST);
            gl::ClearColor(0.2, 0.2, 0.2, 1.);
            gl::Clear(COLOR_BUFFER_BIT | DEPTH_BUFFER_BIT);
        }

        scene.render(self);
        for request in &self.requests {
            submit(request, camera);
        }

        unsafe {
            gl::Disable(DEPTH_TEST);
        }

        for position in &self.debug_requests {
            submit(
                &RenderRequest {
                    vao: self.debug_sphere.vao,
                    index_count: self.debug_sphere.index_count,
                    model: M4::position(position),
                    material: Rc::clone(&self.debug_material),
                },
                camera,
            );
        }

        self.requests.clear();
        self.debug_requests.clear();

        unsafe {
            gl::Flush();
        }
    }

    pub fn draw(&mut self, render_request: RenderRequest) {
        self.requests.push(render_request);
    }

    pub fn draw_debug_sphere(&mut self, position: V3) {
        self.debug_requests.push(position);
    }
}

fn submit(render_request: &RenderRequest, camera: &Camera) {
    render_request.material.shader.run();
    render_request
        .material
        .shader
        .set_m4(c"model", &render_request.model);
    render_request.material.shader.set_m4(c"view", &camera.view);
    render_request
        .material
        .shader
        .set_m4(c"projection", &camera.projection);

    if let Some(texture) = &render_request.material.texture {
        texture.bind(TEXTURE0);
    }

    unsafe {
        gl::BindVertexArray(render_request.vao);
        gl::DrawElements(
            TRIANGLES,
            render_request.index_count as i32,
            UNSIGNED_INT,
            std::ptr::null(),
        );
    }
}
