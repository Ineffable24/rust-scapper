use getset::{Getters};

#[derive(Getters, Clone)]
struct Position {
    #[get = "pub"]
    x: usize,
    #[get = "pub"]
    y: usize
}

impl Position {
    pub fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }
}

#[derive(Getters)]
struct Playground {
    layout: Vec<Vec<char>>,
    #[getset(get = "pub", set = "pub")]
    player_position: Option<Position>
}

impl Playground {
    pub fn new(layout: Vec<Vec<char>>) -> Self {
        Self {
            layout,
            player_position: None
        }
    }
}

pub struct Game {
    playground: Playground,
    fail_on_invalid_step: bool
}

impl Game {

    const LAYOUT_CHAR: char =  '⬜';
    const PLAYER_POS_CHAR: char = '*';
    const MOVE_POS_FORWARD: fn(&Position) -> Position = |pos| { Position::new(*pos.x() - 1, *pos.y()) };
    const MOVE_POS_BACKWARD: fn(&Position) -> Position = |pos|{ Position::new(*pos.x() + 1, *pos.y()) };
    const MOVE_POS_LEFT: fn(&Position) -> Position = |pos| { Position::new(*pos.x(), *pos.y() - 1) };
    const MOVE_POS_RIGHT: fn(&Position) -> Position = |pos| { Position::new(*pos.x(), *pos.y() + 1) };

    pub fn new(size: usize, fail_on_invalid_step: bool) -> Result<Self, String> {
        if size > 20 {
            return Err(String::from("Size must not greater than 20"));
        }

        let layout = vec!(vec!(Self::LAYOUT_CHAR; size); size);
        let playground = Playground::new(layout);
        Ok(Self {playground, fail_on_invalid_step})
    }

    pub fn locate(&mut self, x: usize, y: usize) -> Result<(), String> {
        self.assert_pos_within_playground_range(&x, &y)?;
        self.assert_player_is_not_set()?;
        self.init_position(Position::new(x, y));
        Ok(())
    }

    pub fn step_forward(&mut self) -> Result<(), String> {
        self.move_player(Self::MOVE_POS_FORWARD)
    }

    pub fn step_backward(&mut self) -> Result<(), String> {
        self.move_player(Self::MOVE_POS_BACKWARD)
    }

    pub fn step_left(&mut self) -> Result<(), String> {
        self.move_player(Self::MOVE_POS_LEFT)
    }

    pub fn step_right(&mut self) -> Result<(), String> {
        self.move_player(Self::MOVE_POS_RIGHT)
    }

    pub fn render_layout(&self) -> String {
        let mut stringified_layout = String::from("\nLayout: \n\n");

        for x_vec in self.playground.layout.iter() {
            for y_vec in x_vec.into_iter() {
                stringified_layout.push(*y_vec);
            }
            stringified_layout.push('\n');
        }
        stringified_layout
    }

    fn move_player(&mut self, step: fn(&Position) -> Position) -> Result<(), String> {
        let player_pos = match self.playground.player_position() {
            None => return Err(String::from("Player not set")),
            Some(pos) => pos
        };

        let new_player_pos = step(player_pos);

        let res = self.assert_pos_within_playground_range(new_player_pos.x(), new_player_pos.y());
        if let Err(msg) = res {
            if self.fail_on_invalid_step {
                panic!("Fatal error, {msg}")
            }
            eprintln!("Warn: {msg}")
        } else {
            self.update_pos_on_layout(new_player_pos);
        }

        Ok(())
    }

    fn init_position(&mut self, pos: Position) {
        let pos_ref = self.get_char_ref_on_layout(&pos);
        *pos_ref = Self::PLAYER_POS_CHAR;
        self.playground.player_position = Some(pos);
    }

    fn update_pos_on_layout(&mut self, new_pos: Position) {
        let old_pos = self.playground.player_position().as_ref().unwrap().clone();
        let old_pos_ref = self.get_char_ref_on_layout(&old_pos);
        *old_pos_ref = Self::LAYOUT_CHAR;

        let new_pos_ref = self.get_char_ref_on_layout(&new_pos);
        *new_pos_ref = Self::PLAYER_POS_CHAR;

        self.playground.player_position = Some(new_pos);
    }

    fn get_char_ref_on_layout(&mut self, pos: &Position) -> &mut char {
        self.playground.layout.get_mut(pos.x().clone() - 1)
            .unwrap()
            .get_mut(pos.y().clone() - 1)
            .unwrap()
    }

    fn assert_player_is_not_set(&self) -> Result<(), String> {
        if self.playground.player_position.is_some() {
            return Err(String::from("Player already set"));
        }
        Ok(())
    }

    fn assert_pos_within_playground_range(&self, x: &usize, y: &usize) -> Result<(), String> {
        if x > &self.playground.layout.len()
            || y > &self.playground.layout.len()
            || x < &1 || y < &1
        {
            return Err(String::from("X or Y axis is out of playground range"));
        }
        Ok(())
    }
}
