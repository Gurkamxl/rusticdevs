use ggez::{Context, GameResult};
use ggez::graphics::{self, Canvas, Color, DrawParam, Image, Rect};
use ggez::event::{self, EventHandler};
use ggez::input::keyboard::KeyCode;
use ggez::mint::Point2;
use rand::Rng;

const WINDOW_WIDTH: f32 = 800.0;
const WINDOW_HEIGHT: f32 = 600.0;
const BASKET_WIDTH: f32 = 100.0;
const BASKET_HEIGHT: f32 = 50.0;
const APPLE_SIZE: f32 = 32.0;
const BASKET_SPEED: f32 = 5.0;
const APPLE_SPEED: f32 = 3.0;

struct Resources {
    apple_image: Image,
    basket_image: Image,
    background_image: Image,
}

struct Apple {
    position: Point2<f32>,
}

struct MainState {
    basket_x: f32,
    apples: Vec<Apple>,
    score: i32,
    resources: Resources,
}

impl MainState {
    fn new(ctx: &mut Context) -> GameResult<MainState> {
        let resources = Resources {
            apple_image: Image::from_path(ctx, "/apple.png")?,
            basket_image: Image::from_path(ctx, "/basket.png")?,
            background_image: Image::from_path(ctx, "/background.png")?,
        };

        Ok(MainState {
            basket_x: WINDOW_WIDTH / 2.0 - BASKET_WIDTH / 2.0,
            apples: Vec::new(),
            score: 0,
            resources,
        })
    }

    fn spawn_apple(&mut self) {
        let mut rng = rand::thread_rng();
        let apple = Apple {
            position: Point2 {
                x: rng.gen_range(0.0..WINDOW_WIDTH - APPLE_SIZE),
                y: 0.0,
            },
        };
        self.apples.push(apple);
    }
}

impl EventHandler for MainState {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        if ctx.keyboard.is_key_pressed(KeyCode::Left) && self.basket_x > 0.0 {
            self.basket_x -= BASKET_SPEED;
        }
        if ctx.keyboard.is_key_pressed(KeyCode::Right) && self.basket_x < WINDOW_WIDTH - BASKET_WIDTH {
            self.basket_x += BASKET_SPEED;
        }

        if rand::thread_rng().gen_range(0..100) < 2 {
            self.spawn_apple();
        }

        let basket_rect = Rect::new(
            self.basket_x,
            WINDOW_HEIGHT - BASKET_HEIGHT,
            BASKET_WIDTH,
            BASKET_HEIGHT,
        );

        let mut i = 0;
        while i < self.apples.len() {
            let apple = &mut self.apples[i];
            apple.position.y += APPLE_SPEED;

            let apple_rect = Rect::new(
                apple.position.x,
                apple.position.y,
                APPLE_SIZE,
                APPLE_SIZE,
            );

            if apple_rect.overlaps(&basket_rect) {
                self.apples.remove(i);
                self.score += 1;
                continue;
            }

            if apple.position.y > WINDOW_HEIGHT {
                self.apples.remove(i);
                continue;
            }

            i += 1;
        }

        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        let mut canvas = Canvas::from_frame(ctx, Color::WHITE);

        canvas.draw(
            &self.resources.background_image,
            DrawParam::default().scale([
                WINDOW_WIDTH / self.resources.background_image.width() as f32,
                WINDOW_HEIGHT / self.resources.background_image.height() as f32,
            ])
        );

        canvas.draw(
            &self.resources.basket_image,
            DrawParam::default()
                .dest(Point2 {
                    x: self.basket_x,
                    y: WINDOW_HEIGHT - BASKET_HEIGHT,
                })
                .scale([
                    BASKET_WIDTH / self.resources.basket_image.width() as f32,
                    BASKET_HEIGHT / self.resources.basket_image.height() as f32,
                ])
        );

        for apple in &self.apples {
            canvas.draw(
                &self.resources.apple_image,
                DrawParam::default()
                    .dest(apple.position)
                    .scale([
                        APPLE_SIZE / self.resources.apple_image.width() as f32,
                        APPLE_SIZE / self.resources.apple_image.height() as f32,
                    ])
            );
        }

        let score_text = graphics::Text::new(format!("Score: {}", self.score));
        canvas.draw(
            &score_text,
            DrawParam::default()
                .dest(Point2 { x: 10.0, y: 10.0 })
                .color(Color::BLACK),
        );

        canvas.finish(ctx)?;
        Ok(())
    }
}

fn main() -> GameResult {
    let cb = ggez::ContextBuilder::new("apple_catcher", "you")
        .window_setup(ggez::conf::WindowSetup::default().title("Apple Catcher"))
        .window_mode(ggez::conf::WindowMode::default().dimensions(WINDOW_WIDTH, WINDOW_HEIGHT))
        .add_resource_path("resources");  
    
    let (mut ctx, event_loop) = cb.build()?;
    let state = MainState::new(&mut ctx)?;
    event::run(ctx, event_loop, state)
}
