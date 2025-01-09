use std::time::{Duration, Instant};
use std::collections::VecDeque;
use std::io::{stdout, Result};
use crossterm::{
    ExecutableCommand,
    terminal::{Clear, ClearType, enable_raw_mode, disable_raw_mode},
    cursor::{Hide, Show, MoveTo},
    event::{poll, read, Event, KeyCode},
    style::{Color, SetForegroundColor},
};
use rand::Rng;

const WIDTH: u16 = 40;
const HEIGHT: u16 = 20;
const FRAME_DURATION: Duration = Duration::from_millis(100);

#[derive(Debug, Clone, Copy, PartialEq)]
struct Position {
    x: u16,
    y: u16,
}

#[derive(Debug, PartialEq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

struct Game {
    snake: VecDeque<Position>,
    direction: Direction,
    food: Position,
    score: u32,
    game_over: bool,
}

impl Game {
    fn new() -> Self {
        let initial_pos = Position {
            x: WIDTH / 2,
            y: HEIGHT / 2,
        };
        let mut snake = VecDeque::new();
        snake.push_back(initial_pos);

        Self {
            snake,
            direction: Direction::Right,
            food: Self::generate_food(),
            score: 0,
            game_over: false,
        }
    }

    fn generate_food() -> Position {
        let mut rng = rand::thread_rng();
        Position {
            x: rng.gen_range(1..WIDTH-1),
            y: rng.gen_range(1..HEIGHT-1),
        }
    }

    fn update(&mut self) {
        if self.game_over {
            return;
        }

        let head = self.snake.front().unwrap();
        let new_head = match self.direction {
            Direction::Up => Position { x: head.x, y: head.y.saturating_sub(1) },
            Direction::Down => Position { x: head.x, y: head.y + 1 },
            Direction::Left => Position { x: head.x.saturating_sub(1), y: head.y },
            Direction::Right => Position { x: head.x + 1, y: head.y },
        };

        // Check for collisions
        if new_head.x >= WIDTH || new_head.y >= HEIGHT || 
           self.snake.contains(&new_head) {
            self.game_over = true;
            return;
        }

        self.snake.push_front(new_head);

        // Check if food was eaten
        if new_head.x == self.food.x && new_head.y == self.food.y {
            self.score += 1;
            self.food = Self::generate_food();
        } else {
            self.snake.pop_back();
        }
    }

    fn handle_input(&mut self, key: KeyCode) {
        match key {
            KeyCode::Up if self.direction != Direction::Down => self.direction = Direction::Up,
            KeyCode::Down if self.direction != Direction::Up => self.direction = Direction::Down,
            KeyCode::Left if self.direction != Direction::Right => self.direction = Direction::Left,
            KeyCode::Right if self.direction != Direction::Left => self.direction = Direction::Right,
            _ => {}
        }
    }

    fn draw(&self) -> Result<()> {
        let mut stdout = stdout();
        stdout.execute(Clear(ClearType::All))?;

        // Draw border
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                stdout.execute(MoveTo(x, y))?;
                if y == 0 || y == HEIGHT-1 || x == 0 || x == WIDTH-1 {
                    print!("#");
                }
            }
        }

        // Draw snake
        stdout.execute(SetForegroundColor(Color::Green))?;
        for pos in &self.snake {
            stdout.execute(MoveTo(pos.x, pos.y))?;
            print!("O");
        }

        // Draw food
        stdout.execute(SetForegroundColor(Color::Red))?;
        stdout.execute(MoveTo(self.food.x, self.food.y))?;
        print!("*");

        // Draw score
        stdout.execute(SetForegroundColor(Color::White))?;
        stdout.execute(MoveTo(0, HEIGHT))?;
        print!("Score: {}", self.score);

        if self.game_over {
            stdout.execute(MoveTo(WIDTH/2 - 5, HEIGHT/2))?;
            print!("Game Over!");
            stdout.execute(MoveTo(WIDTH/2 - 11, HEIGHT/2 + 1))?;
            print!("Press 'q' to quit");
        }

        Ok(())
    }
}

fn main() -> Result<()> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = stdout();
    stdout.execute(Hide)?;

    let mut game = Game::new();
    let mut last_update = Instant::now();

    loop {
        // Handle input
        if poll(Duration::from_millis(0))? {
            if let Event::Key(key_event) = read()? {
                match key_event.code {
                    KeyCode::Char('q') => break,
                    key => game.handle_input(key),
                }
            }
        }

        // Update game state
        if last_update.elapsed() >= FRAME_DURATION {
            game.update();
            last_update = Instant::now();
        }

        // Draw game
        game.draw()?;

        // Optional: add a small sleep to prevent excessive CPU usage
        std::thread::sleep(Duration::from_millis(10));
    }

    // Cleanup
    disable_raw_mode()?;
    stdout.execute(Show)?;
    stdout.execute(Clear(ClearType::All))?;
    stdout.execute(MoveTo(0, 0))?;

    Ok(())
}
