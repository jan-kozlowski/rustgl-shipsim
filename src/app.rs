extern crate gl;
use std::{cell::RefCell, rc::Rc};

use anyhow::anyhow;
use glfw::{Context, Glfw, PWindow};

use crate::scene::{Draw, Scene};

struct State {
    redraw: bool,
    scene: Scene,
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

        let (width, height) = window.get_framebuffer_size();

        gl::load_with(|procname| {
            window
                .get_proc_address(procname)
                .map_or(std::ptr::null(), |f| f as *const _)
        });

        let state = Rc::new(RefCell::new(State {
            redraw: true,
            scene: Scene::new()?,
        }));

        let mut app = Self {
            glfw,
            window,
            state,
        };

        let state = Rc::clone(&app.state);
        app.window
            .set_framebuffer_size_callback(move |window, width, height| {
                unsafe {
                    gl::Viewport(0, 0, width, height);
                }
                state.borrow_mut().redraw = true;
            });

        Ok(app)
    }

    pub fn message_loop(mut self) {
        while !self.window.should_close() {
            self.redraw();

            self.glfw.wait_events();
        }
    }

    fn redraw(&mut self) {
        let mut state = self.state.borrow_mut();

        if state.redraw {
            state.scene.draw();
            state.redraw = false;
            self.window.swap_buffers();
        }
    }
}
