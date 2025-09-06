#![allow(unused)]
use ::raylib::prelude::*;
use ::std::io;
use raylib::ffi::{CheckCollisionCircleRec, DrawCircle, RayCollision};

//TODO: add player scores, first tp five wins.

//TODO: zed floating pop ups.
//HACK: use a state manager??, will allow resuming the game from the last saved progress.
//TODO: add implementation for collision detection; requires a rectangle.

//TODO: use foot for the floating terminal instead.
//HACK: use modulus to wrap around, or reverse the velocity.
//TODO: add a screen dimension var to for bounds calculations.
//TODO: have players choose thier own colour.

const GAME_STATE_FILE_PATH: &str = "./state.json";

struct GameState {
    //TODO: add impl block for state manipulation functionality.
    ball: Ball,
    players: Vec<Player>,
    paddles: Vec<Paddle>,
}



struct Player {
    //TODO: have a player have their own Paddle??
    kind: PlayerType,
    name: String,
    score: i32,
}

impl Player {
    fn construct_player(name: String, kind: PlayerType) -> Player {
        Player {
            score: 0,
            name,
            kind,
//use::raylib::ffi;
        }
    }
}
enum PaddleType {
    Computer,
    Player,
}

enum PlayerType {
    Computer,
    Player,
}

struct Paddle {
    kind: PaddleType,
    dimensions: (i32, i32),
    position: (i32, i32),
}
impl Paddle {
    fn create_paddle(kind: PaddleType, dimensions: (i32, i32), position: (i32, i32)) -> Self {
        Paddle {
            kind,
            dimensions,
            position,
        }
        //call the create rectangle function from here
    }
    fn move_paddle(&mut self, velocity: i32) {
        //self.position.0 += velocity;
        self.position.1 += velocity;
    }
    fn create_rectangle(&self) -> Rectangle {
        //FIX: change the parameters to floats.
        let mut paddle = Rectangle::new(
            self.position.0 as f32,
            self.position.1 as f32,
            self.dimensions.0 as f32,
            self.dimensions.1 as f32,
        );
        paddle
    }
}

struct Ball {
    radius: f32,
    center: (i32, i32),
    velocity: Vector2,
}
impl Ball {
    //why not draw the ball inside the implementation block using raylib.
    fn create_ball(radius: f32, center: (i32, i32), velocity: (i32, i32)) -> Self {
        Ball { radius, center, 
        velocity: Vector2::new(velocity.0 as f32, velocity.1 as f32)}
    }
    //TODO: consinder taking a reference to velocity to make changes persistent.
    fn move_ball(&mut self, velocity: &mut i32, width: i32, height: i32, l_rect: &Rectangle, r_rect: &Rectangle) {
        self.center.0 += *velocity;
        self.center.1 += self.velocity.y as i32;

        //TODO: increment players cores respectively.

        //right edge collision.
        if self.center.0 >= (width - self.radius as i32) {
            self.center.0 = width - self.radius as i32;
            *velocity *= -1;

        //left edge collision.
        } else if self.center.0 <= 0 {
            *velocity *= -1;

        //bottom edge collision.
        } else if self.center.1 >= (height - self.radius as i32) {
            self.center.1 = height - self.radius as i32;
            self.velocity.y *= -1.0;

        //top edge collision
        } else if self.center.1 <= 0 {
            self.velocity.y *= -1.0;

        // paddle collisions.
        } else if check_collisions(l_rect, &self, r_rect) {
            *velocity *= -1;
        }
    }
}

fn main() {
    //TODO: add game state initialization.

    println!("Enter your preferred username: ");
    let mut player_name = String::new();
    io::stdin().read_line(&mut player_name).unwrap();

    let (mut rl, thread) = raylib::init().size(1000, 700).title("Rust-Pong").build();
    rl.set_target_fps(60);

    //getting screen dimensions.
    let height = rl.get_screen_height();
    let width = rl.get_screen_width();

    let  mut ball_velocity = 3;
    let mut paddle_velocity = 3;

    //initializing structs.
    //TODO: use the functions in impl block to create a player.
    let mut computer = Player {
        kind: PlayerType::Computer,
        name: String::from("computer"),
        score: 0,
    };

    let mut ball = Ball::create_ball(15.0, (width / 2, height / 2), (3,3));
    let mut player1 = Player::construct_player(player_name.clone(), PlayerType::Player);
    let mut computer_paddle =
        Paddle::create_paddle(PaddleType::Computer, (10, 70), (10, height / 2));

    let mut player1_paddle = Paddle::create_paddle(PaddleType::Player, (10,70), (width - 20, height / 2));

    while !rl.window_should_close() {
        //NOTE: temporary fix below move, offlaod to struct method.
        if rl.is_key_down(KeyboardKey::KEY_UP) && player1_paddle.position.1 >= 0 {
            //paddle_velocity *= -1;
            //player1_paddle.move_paddle(paddle_velocity);

            //temporary fix. move logic below to struct method.
            //HACK: try using an optional toggle to move_paddle to indicate moving up or down.
            player1_paddle.position.1 -= 3

        } else if rl.is_key_down(KeyboardKey::KEY_DOWN) && player1_paddle.position.1 <= height {
            player1_paddle.move_paddle(paddle_velocity);
        }


        let mut d = rl.begin_drawing(&thread);

        d.clear_background(Color::BLACK);
        //draw_loading_screen(&mut d);
        d.draw_text(
            format!("Welcome to Pong-rs {}", player1.name).as_str(),
            width / 2,
            20,
            15,
            Color::STEELBLUE,
        );
        ball.move_ball(&mut ball_velocity, width, height, &computer_paddle.create_rectangle(), &player1_paddle.create_rectangle());
        
        //computer_paddle.move_paddle(velocity);
        //NOTE: temporary fix below.
        computer_paddle.position.1 = ball.center.1;


        d.clear_background(Color::BLACK);
        draw_scene(&mut d, height, width, &ball, &computer_paddle, &player1_paddle);
    
    }
}

//HACK: try using the game state maybe to access values. Also updates game state automatically??
fn draw_scene(window: &mut RaylibDrawHandle, height: i32, width: i32, ball: &Ball, computer_paddle: &Paddle, player_paddle: &Paddle) {
    window.clear_background(Color::BLACK);
    window.draw_circle(ball.center.0, ball.center.1, ball.radius, Color::WHEAT);
    window.draw_line(width / 2, 0, width / 2, height, Color::YELLOWGREEN);
    window.draw_rectangle_rec(computer_paddle.create_rectangle(), Color::YELLOW);
    window.draw_rectangle_rec(player_paddle.create_rectangle(), Color::YELLOW);
}

fn draw_loading_screen(window: &mut RaylibDrawHandle) {
    window.clear_background(Color::BLACK);
    let welcome_message = "Welcome to Pong-rs: Enter Username";
    window.draw_text(
        welcome_message,
        (1000 - welcome_message.len() as i32) / 2,
        5,
        20,
        Color::BLUEVIOLET,
    );
    //window.clear_background(Color::BLACK);
}

fn check_collisions(l_rect: &Rectangle, circle: &Ball, r_rect: &Rectangle) -> bool {
    let circle_pos = ffi::Vector2{x: circle.center.0 as f32, y: circle.center.1 as f32};
    unsafe {
        if CheckCollisionCircleRec(circle_pos, circle.radius, l_rect.into()) {
            true
        } else if CheckCollisionCircleRec(circle_pos, circle.radius, r_rect.into()) {
            true
        } else {
            false
        }
    }
}
