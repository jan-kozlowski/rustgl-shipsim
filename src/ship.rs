use crate::{
    app::Tick,
    camera::{Camera, Draw},
    math::{M4, V2, V3},
    model::Model,
    shader::Shader,
    texture::Texture,
};
use gl::{DEPTH_TEST, TEXTURE0};
use std::{f32, ffi::CString};

pub struct Ship {
    model: Model,
    shader: Shader,
    texture: Texture,
    buoyancy_force_points: Vec<V3>,
    debug_sphere: Model,
    debug_shader: Shader,
    debug_points: Vec<V3>,
}

impl Ship {
    pub fn new() -> anyhow::Result<Self> {
        let vertex_source = CString::new(include_str!("shaders/ship.vert.glsl"))?;
        let fragment_source = CString::new(include_str!("shaders/ship.frag.glsl"))?;
        let shader = Shader::new(vertex_source.as_c_str(), fragment_source.as_c_str())?;

        let texture = Texture::new("./assets/color_atlas.png")?;
        shader.run();
        shader.set_i(c"color_texture", 0);

        let model = Model::from_path("./assets/ship.fbx")?;

        let buoyancy_force_points = vec![
            V3::new(2.15473, 0., 1.13055),
            V3::new(2.15473, 0., -1.13055),
            V3::new(-3.49735, 0., 0.230779),
            V3::new(-3.49735, 0., -0.230779),
            // extra
            V3::new(-0.245519, 0., 1.13055),
            V3::new(0.245519, 0., -1.13055),
            V3::new(-5.62309, 1.67688, 0.245493),
            V3::new(-5.62309, 1.67688, -0.245493),
            V3::new(2.9918, 1.64146, 1.87762),
            V3::new(2.9918, 1.64146, -1.87762),
            V3::new(5.59163, 2.02363, 0.961698),
            V3::new(5.59163, 2.02363, -0.961698),
        ];

        let vertex_source = CString::new(include_str!("shaders/debug.vert.glsl"))?;
        let fragment_source = CString::new(include_str!("shaders/debug.frag.glsl"))?;
        let debug_shader = Shader::new(vertex_source.as_c_str(), fragment_source.as_c_str())?;
        let debug_sphere = Model::from_path("./assets/debug_sphere.fbx")?;

        Ok(Self {
            model,
            shader,
            texture,
            buoyancy_force_points,
            debug_sphere,
            debug_shader,
            debug_points: vec![],
        })
    }
}

impl Draw for Ship {
    fn draw(&self, camera: &Camera) {
        self.shader.run();
        self.texture.bind(TEXTURE0);

        self.shader
            .set_m4(c"model", &M4::model(&self.model.transform));
        self.shader.set_m4(c"view", &camera.view);
        self.shader.set_m4(c"projection", &camera.projection);

        self.model.draw(camera);

        let model = M4::model(&self.model.transform);
        unsafe {
            gl::Disable(DEPTH_TEST);
            for point in &self.debug_points {
                self.debug_shader.run();

                let world_position = point.local_to_world(&model);
                self.debug_shader
                    .set_m4(c"model", &M4::position(&world_position));
                self.debug_shader.set_m4(c"view", &camera.view);
                self.debug_shader.set_m4(c"projection", &camera.projection);
                self.debug_sphere.draw(camera);
            }
            gl::Enable(DEPTH_TEST);
        }
    }
}

impl Tick for Ship {
    fn update(&mut self, delta_time_seconds: f32, uptime_seconds: f32) {
        self.debug_points = self
            .buoyancy_force_points
            .iter()
            .map(|point| {
                let offset = wave_offset(&point.xz(), uptime_seconds);
                V3::new(point.x + offset.x, offset.y, point.z + offset.z)
            })
            .collect();
    }
}

const GRAVITY: f32 = 9.81;

fn wave(position: &V2, direction: V2, steepness: f32, wave_length: f32, time: f32) -> V3 {
    let k = 2. * f32::consts::PI / wave_length;
    let c = (GRAVITY / k).sqrt();
    let d = direction.normalize();
    let f = k * (d.dot(position) - c * time);
    let a = steepness / k;

    V3::new(d.x * a * f.cos(), a * f.sin(), d.y * a * f.cos())
}

fn wave_offset(position: &V2, time: f32) -> V3 {
    wave(position, V2::new(1., -1.), 0.1, 5., time)
        + wave(position, V2::new(1., 0.5), 0.5, 10., time)
}

fn buoyancy_force(water_immersion: f32) -> f32 {
    // TODO
    let density = 1.;
    let v = water_immersion.max(0.);
    density * GRAVITY * v
}
