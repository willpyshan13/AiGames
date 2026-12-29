mod app;
pub mod angry_birds_canvas;
pub mod angry_birds_game;
pub mod angry_birds_levels;
pub mod bad_piggies_game;
pub mod battle_city_canvas;
pub mod battle_city_game;
pub mod battle_city_levels;
pub mod bnb_game;
pub mod cadillacs_dinosaurs_canvas;
pub mod cadillacs_dinosaurs_game;
pub mod cadillacs_dinosaurs_levels;
pub mod carrot_defense_canvas;
pub mod carrot_defense_game;
pub mod carrot_defense_levels;
pub mod cloud_walk_game;
pub mod contra_canvas;
pub mod contra_game;
pub mod contra_levels;
pub mod game;
pub mod gatefront_game;
pub mod kov_canvas;
pub mod kov_game;
pub mod kov_levels;
pub mod mario_canvas;
pub mod mario_game;
pub mod mario_levels;
pub mod magcube_game;
mod math;
pub mod math_canvas;
pub mod math_odyssey_game;
pub mod mecha_survivor_game;
pub mod metal_slug_canvas;
pub mod metal_slug_game;
pub mod metal_slug_levels;
pub mod poly_bridge_game;
pub mod puzzle_game;
pub mod townscaper_game;
pub mod world_of_goo_game;

pub fn run() {
    app::run();
}

#[cfg(target_os = "android")]
#[bevy::prelude::bevy_main]
fn main() {
    run();
}
