mod difficulty;
mod entities;
mod event_handler;
mod game_state;
mod map;
mod menu;
mod renderer;

use crate::difficulty::Difficulty;
use crate::game_state::state::MainState;
use crate::map::{WINDOW_HEIGHT, WINDOW_WIDTH};
use ggez::{ContextBuilder, GameResult, event};
use std::env;

fn main() -> GameResult {
    let args: Vec<String> = env::args().collect();
    let difficulty = if args.len() > 1 {
        match args[1].to_lowercase().as_str() {
            "easy" => Difficulty::Easy,
            "hard" => Difficulty::Hard,
            _ => Difficulty::Medium,
        }
    } else {
        Difficulty::Medium
    };

    println!("========================================");
    println!("GAME STARTED | DIFFICULTY: {:?}", difficulty);
    println!("========================================");

    let (mut ctx, event_loop) = ContextBuilder::new("rust_td_prod", "dev")
        .window_setup(ggez::conf::WindowSetup::default().title("Tower Defense Production"))
        .window_mode(
            ggez::conf::WindowMode::default()
                .dimensions(WINDOW_WIDTH, WINDOW_HEIGHT)
                .resizable(false),
        )
        .build()?;

    let state = MainState::new(&mut ctx, difficulty)?;
    event::run(ctx, event_loop, state)
}
