mod map_impl;
mod map_parser;
mod mock_impl;

use macroquad::prelude::*;
use map_impl::Map;
use mock_impl::Mock;

use movement::motor::MotorSide;

extern crate communication;
extern crate movement;

fn window_conf() -> Conf {
    Conf {
        window_title: "RobolabMock".to_owned(),
        high_dpi: true,
        platform: miniquad::conf::Platform {
            // linux_backend: miniquad::conf::LinuxBackend::WaylandOnly,
            ..Default::default()
        },
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
pub async fn main() {
    let mut map = Map::new();
    map.parse("./data/planets/json/Mebi.json");
    // map.parse("./data/planets/json/Leinad.json");

    let mut bot = movement::movement_impl::Movement::new();
    // bot.motors.set_speed(100, MotorSide::Both);
    // bot.motors.set_speed(0, MotorSide::Left);
    // bot.motors.set_speed(0, MotorSide::Right);

    let mut mock = Mock::new(map, bot);

    // let mut _c = communication::create_communication();
    let mut _p = planet::create_planet();
    println!("Hello from sim!");

    loop {
        clear_background(WHITE);

        mock.render();

        next_frame().await
    }
}
