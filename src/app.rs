extern crate gl;
use crate::{asset_store::AssetStore, camera::Camera, renderer::Renderer, scene::Scene};
use anyhow::anyhow;
use glfw::{Context, Glfw, PWindow};
use std::{cell::RefCell, rc::Rc, time::Instant};

pub trait Tick {
    fn update(&mut self, delta_time_seconds: f32, uptime_seconds: f32);
}

struct State {
    scene: Scene,
    camera: Camera,
    start_time: Instant,
}

pub struct App {
    state: Rc<RefCell<State>>,
    renderer: Renderer,
    asset_store: AssetStore,
    window: PWindow,
    glfw: Glfw,
}

impl App {
    pub fn new() -> anyhow::Result<Self> {
        let mut glfw = glfw::init_no_callbacks()?;
        glfw.window_hint(glfw::WindowHint::ContextVersion(4, 6));
        glfw.window_hint(glfw::WindowHint::OpenGlProfile(
            glfw::OpenGlProfileHint::Core,
        ));

        let (mut window, _) = glfw
            .create_window(300, 300, "openGL shipsim", glfw::WindowMode::Windowed)
            .ok_or_else(|| anyhow!("Failed to create window"))?;
        window.make_current();
        glfw.set_swap_interval(glfw::SwapInterval::None);

        gl::load_with(|procname| {
            window
                .get_proc_address(procname)
                .map_or(std::ptr::null(), |f| f as *const _)
        });

        let (width, height) = window.get_framebuffer_size();
        let camera = Camera::new(width, height);
        let renderer = Renderer::new();
        let asset_store = AssetStore::new()?;
        let state = Rc::new(RefCell::new(State {
            scene: Scene::new(&asset_store),
            camera,
            start_time: Instant::now(),
        }));

        let mut app = Self {
            glfw,
            window,
            state,
            renderer,
            asset_store,
        };

        let state = Rc::clone(&app.state);
        app.window
            .set_framebuffer_size_callback(move |_window, width, height| {
                unsafe {
                    gl::Viewport(0, 0, width, height);
                }
                let mut state = state.borrow_mut();
                state.camera.on_window_resize(width, height);
            });

        Ok(app)
    }

    pub fn message_loop(mut self) {
        let mut last = self.state.borrow().start_time;
        while !self.window.should_close() {
            let now = Instant::now();
            let uptime_seconds = self.state.borrow().start_time.elapsed().as_secs_f32();
            let delta_time_seconds = (now - last).as_secs_f32();
            last = now;

            self.update(delta_time_seconds, uptime_seconds);
            self.glfw.poll_events();
        }
    }

    fn redraw(&mut self) {
        let state = self.state.borrow();
        let uptime_seconds = state.start_time.elapsed().as_secs_f32();
        self.renderer.render_scene(
            &state.scene,
            &state.camera,
            &self.asset_store,
            uptime_seconds,
        );
        self.window.swap_buffers();
    }
}

impl Tick for App {
    fn update(&mut self, delta_time_seconds: f32, uptime_seconds: f32) {
        self.state
            .borrow_mut()
            .scene
            .update(delta_time_seconds, uptime_seconds);
        self.redraw();
    }
}
