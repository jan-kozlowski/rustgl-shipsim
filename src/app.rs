extern crate gl;
use anyhow::anyhow;
use gl::{COLOR_BUFFER_BIT, DEPTH_BUFFER_BIT, DEPTH_TEST};
use glfw::{Context, Glfw, PWindow};

use crate::scene::{Draw, Scene};

struct State {
    redraw: bool,
    scene: Scene,
}

pub struct App {
    glfw: Glfw,
    window: PWindow,
    state: State,
}

impl App {
    pub fn new() -> anyhow::Result<Self> {
        let mut glfw = glfw::init_no_callbacks()?;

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

        let state = State {
            redraw: true,
            scene: Scene::new(),
        };

        Ok(Self {
            glfw,
            window,
            state,
        })
    }

    pub fn message_loop(mut self) {
        while !self.window.should_close() {
            self.redraw();

            self.glfw.wait_events();
        }
    }

    fn redraw(&mut self) {
        if !self.state.redraw {
            return;
        }

        unsafe {
            gl::ClearColor(1., 1., 1., 1.);
            gl::Clear(COLOR_BUFFER_BIT | DEPTH_BUFFER_BIT);
            gl::Enable(DEPTH_TEST);
            self.state.scene.draw();
            gl::Flush();
        }

        self.state.redraw = false;
        self.window.swap_buffers();
    }
}
