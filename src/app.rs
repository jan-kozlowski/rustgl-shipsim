extern crate gl;
use std::{cell::RefCell, rc::Rc};

use anyhow::anyhow;
use glfw::{Context, Glfw, PWindow};

use crate::{
    camera::{Camera, Draw},
    scene::Scene,
};

struct State {
    redraw: bool,
    scene: Scene,
    camera: Camera,
}

pub struct App {
    glfw: Glfw,
    window: PWindow,
    state: Rc<RefCell<State>>,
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

        gl::load_with(|procname| {
            window
                .get_proc_address(procname)
                .map_or(std::ptr::null(), |f| f as *const _)
        });

        let (width, height) = window.get_framebuffer_size();
        let camera = Camera::new(width, height);
        let state = Rc::new(RefCell::new(State {
            redraw: true,
            scene: Scene::new()?,
            camera,
        }));

        let mut app = Self {
            glfw,
            window,
            state,
        };

        let state = Rc::clone(&app.state);
        app.window
            .set_framebuffer_size_callback(move |_window, width, height| {
                unsafe {
                    gl::Viewport(0, 0, width, height);
                }
                let mut state = state.borrow_mut();
                state.redraw = true;
                state.camera.on_window_resize(width, height);
            });

        Ok(app)
    }

    pub fn message_loop(mut self) {
        while !self.window.should_close() {
            self.redraw();

            self.glfw.poll_events();
        }
    }

    fn redraw(&mut self) {
        let mut state = self.state.borrow_mut();

        if state.redraw {
            state.scene.draw(&state.camera);
            state.redraw = false;
            self.window.swap_buffers();
        }
    }
}
