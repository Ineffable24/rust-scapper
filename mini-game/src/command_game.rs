use std::fs::read;
use std::io::{stdin, BufRead};
use crate::game::Game;
use crate::game_wrapper::GameWrapper;

pub struct CommandGame {
    game: Game
}

impl GameWrapper for CommandGame {

    type Wrapper = CommandGame;

    fn new(size: usize, fail_on_invalid_step: bool) -> Result<Self, String> {
        match Game::new(size, fail_on_invalid_step) {
            Ok(game) => Ok(Self {game}),
            Err(msg) => Err(msg)
        }
    }

    fn launch(mut self) {
        self.game.locate(1, 1).unwrap();

        for line in stdin().lines() {
            match line {
                Ok(operation) => {
                    let exit = self.handle_operation(operation.as_str());
                    let layout = self.game.render_layout();
                    println!("{layout}");
                    if exit {
                        println!("Finishing game...");
                        break;
                    }
                }
                Err(err) => {
                    eprintln!("Error occurred while reading an operation, err = {err}");
                    break;
                }
            }
        }
    }
}

impl CommandGame {

    const AVAILABLE_OPS_TEXT : &'static str = r#"
    Available:
      - forward
      - backward
      - left
      - right
      - list
      - exit
    "#;

    fn handle_operation(&mut self, operation: &str) -> bool {
        match operation {
            "forward" => self.game.step_forward().unwrap(),
            "backward" => self.game.step_backward().unwrap(),
            "left" => self.game.step_left().unwrap(),
            "right" => self.game.step_right().unwrap(),
            "list" => println!("{}", Self::AVAILABLE_OPS_TEXT),
            "exit" => return true,
            _ => println!("Unexcepted command. Available: forward, backward, left, right, exit")
        }
        false
    }
}