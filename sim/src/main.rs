mod map_impl;
mod map_parser;

use macroquad::prelude::*;
use map_impl::Map;

extern crate communication;
<<<<<<< HEAD
// extern crate movement;
extern crate mock;
=======
extern crate mock;
extern crate movement;
>>>>>>> 672dde069354b230b015a93ad489f5f4b62c45ad
extern crate planet;

#[macroquad::main("RobolabMock")]
pub async fn main() {
    let mut map = Map::new();
    let mut _v = mock::create_mock();
    let mut _c = communication::create_communication();
    // let mut _m = movement::create_movement();
    let mut _p = planet::create_planet();
    println!("Hello from bot!");

    loop {
        clear_background(RED);

        map.render();

        next_frame().await
    }
}
