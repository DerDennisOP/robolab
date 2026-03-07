mod map_impl;
mod map_parser;
mod mock_impl;

#[cfg(test)]
mod tests;

extern crate brain;

use brain::brain_impl::Brain;
use macroquad::prelude::*;
use map_impl::Map;
use mock_impl::Mock;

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
    // map.parse("./data/planets/json/Mebi.json");
    map.parse("./data/planets/json/Leinad.json");

    let bot = Brain::new();
    let mut mock = Mock::new(map, bot);

    println!("==== SIM ====");

    loop {
        clear_background(LIGHTGRAY);
        mock.render();
        mock.invalidate();
        next_frame().await
    }
}
