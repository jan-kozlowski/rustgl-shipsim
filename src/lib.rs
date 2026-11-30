use crate::app::App;

mod camera;
mod app;
mod math;
mod mesh;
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
