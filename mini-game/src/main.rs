use std::io;
use std::io::stdin;
use crate::command_game::CommandGame;
use crate::game_wrapper::GameWrapper;

mod command_game;
mod game_wrapper;
mod game;

fn main() {
    CommandGame::new(2, false)
        .unwrap()
        .launch()
}
