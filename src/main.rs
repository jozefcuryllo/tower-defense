mod map;
mod entities;
mod game_state;
mod menu;
mod renderer;

use ggez::{ContextBuilder, GameResult, event};
use crate::map::{WINDOW_WIDTH, WINDOW_HEIGHT};
use crate::game_state::MainState;

fn main() -> GameResult {
    let (mut ctx, event_loop) = ContextBuilder::new("rust_td_prod", "dev")
        .window_setup(ggez::conf::WindowSetup::default().title("Tower Defense Production"))
        .window_mode(
            ggez::conf::WindowMode::default()
                .dimensions(WINDOW_WIDTH, WINDOW_HEIGHT)
                .resizable(true),
        )
        .build()?;

    let state = MainState::new(&mut ctx)?;
    event::run(ctx, event_loop, state)
}