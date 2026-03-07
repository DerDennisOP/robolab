mod map_impl;
mod map_parser;
mod mock_impl;

use macroquad::prelude::*;
use map_impl::Map;
use mock_impl::Mock;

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
    map.parse("./planet.json");

    let mut mock = Mock::new(map);

    // let mut _c = communication::create_communication();
    let mut _m = movement::create_movement();
    let mut _p = planet::create_planet();
    println!("Hello from sim!");

    loop {
        clear_background(WHITE);

        mock.render();

        next_frame().await
    }
}
