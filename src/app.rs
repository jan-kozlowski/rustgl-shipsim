extern crate gl;
use crate::{asset_store::AssetStore, camera::Camera, renderer::Renderer, scene::Scene};
use anyhow::anyhow;
use glfw::{Action, Context, Glfw, GlfwReceiver, Key, PWindow, WindowEvent};
use std::time::Instant;

pub trait Tick {
    fn update(&mut self, delta_time_seconds: f32, uptime_seconds: f32);
}

struct State {
    scene: Scene,
    camera: Camera,
    start_time: Instant,
}

pub struct App {
    state: State,
    renderer: Renderer,
    asset_store: AssetStore,
    window: PWindow,
    glfw: Glfw,
    events: GlfwReceiver<(f64, WindowEvent)>,
}

impl App {
    pub fn new() -> anyhow::Result<Self> {
        let mut glfw = glfw::init_no_callbacks()?;
        glfw.window_hint(glfw::WindowHint::ContextVersion(4, 6));
        glfw.window_hint(glfw::WindowHint::OpenGlProfile(
            glfw::OpenGlProfileHint::Core,
        ));

        let (mut window, events) = glfw
            .create_window(300, 300, "openGL shipsim", glfw::WindowMode::Windowed)
            .ok_or_else(|| anyhow!("Failed to create window"))?;
        window.make_current();
        glfw.set_swap_interval(glfw::SwapInterval::None);
        gl::load_with(|procname| {
            window
                .get_proc_address(procname)
                .map_or(std::ptr::null(), |f| f as *const _)
        });

        window.set_framebuffer_size_polling(true);
        window.set_refresh_polling(true);
        window.set_key_polling(true);

        let (width, height) = window.get_framebuffer_size();
        let camera = Camera::new(width, height);
        let renderer = Renderer::new();
        let asset_store = AssetStore::new()?;
        let state = State {
            scene: Scene::new(&asset_store),
            camera,
            start_time: Instant::now(),
        };

        Ok(Self {
            glfw,
            window,
            state,
            renderer,
            asset_store,
            events,
        })
    }

    pub fn message_loop(mut self) {
        let mut last = self.state.start_time;
        while !self.window.should_close() {
            self.glfw.poll_events();
            let events: Vec<_> = glfw::flush_messages(&self.events).collect();
            for (_, event) in events {
                self.handle_event(event);
            }

            let now = Instant::now();
            let uptime_seconds = self.state.start_time.elapsed().as_secs_f32();
            let delta_time_seconds = (now - last).as_secs_f32();
            last = now;

            self.update(delta_time_seconds, uptime_seconds);
        }
    }

    fn handle_event(&mut self, event: WindowEvent) {
        match event {
            WindowEvent::FramebufferSize(width, height) => self.reshape(width, height),
            WindowEvent::Key(key, _, action, _) => self.keyboard(key, action),
            _ => {}
        }
    }

    fn reshape(&mut self, width: i32, height: i32) {
        if width == 0 || height == 0 {
            return;
        }

        unsafe {
            gl::Viewport(0, 0, width, height);
        }
        self.state.camera.on_window_resize(width, height);
    }

    fn redraw(&mut self) {
        let uptime_seconds = self.state.start_time.elapsed().as_secs_f32();
        self.renderer.render_scene(
            &self.state.scene,
            &self.state.camera,
            &self.asset_store,
            uptime_seconds,
        );
        self.window.swap_buffers();
    }

    fn keyboard(&mut self, key: Key, action: Action) {
        if matches!(action, Action::Press | Action::Release)
            && let Key::Escape = key
        {
            self.window.set_should_close(true);
        }
    }
}

impl Tick for App {
    fn update(&mut self, delta_time_seconds: f32, uptime_seconds: f32) {
        self.state.scene.update(delta_time_seconds, uptime_seconds);
        self.redraw();
    }
}
