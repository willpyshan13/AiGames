mod app;
pub mod bnb_game;
pub mod cloud_walk_game;
pub mod game;
pub mod magcube_game;
mod math;
pub mod puzzle_game;

pub fn run() {
    app::run();
}

#[cfg(target_os = "android")]
#[bevy::prelude::bevy_main]
fn main() {
    run();
}
