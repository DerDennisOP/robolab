use macroquad::prelude::*;

extern crate communication;
// extern crate movement;
extern crate planet;
extern crate mock;

#[macroquad::main("RobolabMock")]
pub async fn main() {
    let mut _v = mock::create_mock();
    let mut _c = communication::create_communication();
    // let mut _m = movement::create_movement();
    let mut _p = planet::create_planet();
    println!("Hello from bot!");

    loop {
        clear_background(RED);

        draw_line(40.0, 40.0, 100.0, 200.0, 15.0, BLUE);
        draw_rectangle(screen_width() / 2.0 - 60.0, 100.0, 120.0, 60.0, GREEN);
        draw_circle(screen_width() - 30.0, screen_height() - 30.0, 15.0, YELLOW);
        draw_text("HELLO", 20.0, 20.0, 20.0, DARKGRAY);

        next_frame().await
    }
}
