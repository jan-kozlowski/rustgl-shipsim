use crate::app::App;

mod app;
mod scene;
mod ship;
mod utils;
mod math;

pub fn run() {
    let app = App::new().unwrap();
    app.message_loop();
}
