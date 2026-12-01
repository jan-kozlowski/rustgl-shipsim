use crate::app::App;

mod app;
mod asset_store;
mod camera;
mod material;
mod math;
mod model;
mod physics_body;
mod renderer;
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
