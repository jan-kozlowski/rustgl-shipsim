use crate::app::App;

mod physics_body;
mod app;
mod camera;
mod math;
mod model;
mod scene;
mod shader;
mod ship;
mod texture;
mod water;

pub fn run() {
    match App::new() {
        Ok(app) => app.message_loop(),
        Err(error) => eprintln!("app failed to start: \n{error}"),
    }
}
