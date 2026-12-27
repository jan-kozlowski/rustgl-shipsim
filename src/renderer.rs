use crate::{
    asset_store::{AssetStore, AssetType},
    camera::Camera,
    material::Material,
    math::{M4, V3},
    scene::Scene,
};
use gl::{
    COLOR_BUFFER_BIT, DEPTH_BUFFER_BIT, DEPTH_TEST, TEXTURE0, TRIANGLES, UNSIGNED_INT,
    types::GLuint,
};
use std::rc::Rc;

pub trait Render {
    fn render(&self, renderer: &mut Renderer, uptime_seconds: f32);
}

pub struct RenderRequest {
    pub vao: GLuint,
    pub index_count: usize,
    pub model: M4,
    pub material: Rc<Material>,
}

pub struct Renderer {
    requests: Vec<RenderRequest>,
    debug_requests: Vec<(V3, V3)>,
}

impl Renderer {
    pub fn new() -> Self {
        Self {
            requests: Vec::new(),
            debug_requests: Vec::new(),
        }
    }

    pub fn render_scene(
        &mut self,
        scene: &Scene,
        camera: &Camera,
        asset_store: &AssetStore,
        uptime_seconds: f32,
    ) {
        unsafe {
            gl::Enable(DEPTH_TEST);
            gl::ClearColor(0.2, 0.2, 0.2, 1.);
            gl::Clear(COLOR_BUFFER_BIT | DEPTH_BUFFER_BIT);
        }

        scene.render(self, uptime_seconds);
        for request in &self.requests {
            submit(request, camera);
        }
        self.requests.clear();

        #[cfg(debug_assertions)]
        {
            unsafe {
                gl::Disable(DEPTH_TEST);
            }
            let (debug_sphere, debug_material) = asset_store.load(AssetType::DebugSphere);
            for (position, color) in &self.debug_requests {
                debug_material.shader.run();
                debug_material.shader.set_v3(c"debug_color", color);
                submit(
                    &RenderRequest {
                        vao: debug_sphere.vao,
                        index_count: debug_sphere.index_count,
                        model: M4::position(position),
                        material: Rc::clone(&debug_material),
                    },
                    camera,
                );
            }
            self.debug_requests.clear();
        }

        unsafe {
            gl::Flush();
        }
    }

    pub fn draw(&mut self, render_request: RenderRequest) {
        self.requests.push(render_request);
    }

    pub fn draw_debug_sphere(&mut self, position: V3, color: V3) {
        self.debug_requests.push((position, color));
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
    render_request
        .material
        .shader
        .set_v3(c"camera_position", &camera.position);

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
