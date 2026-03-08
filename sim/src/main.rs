mod mock_impl;
mod mockmap_impl;
mod mockmap_parser;

#[cfg(test)]
mod tests;

extern crate brain;

use brain::brain_impl::Brain;
use macroquad::prelude::*;
use mock_impl::Mock;
use mockmap_impl::MockMap;

fn window_conf() -> Conf {
    Conf {
        window_title: "RobolabMock".to_owned(),
        high_dpi: true,
        platform: miniquad::conf::Platform {
            // linux_backend: miniquad::conf::LinuxBackend::WaylandWithX11Fallback,
            ..Default::default()
        },
        ..Default::default()
    }
}

fn setup_mock() -> Mock {
    let mut map = MockMap::new();
    map.parse("./data/planets/json/Mebi.json");
    // map.parse("./data/planets/json/Leinad.json");
    // map.parse("./data/planets/json/Boseman.json");

    let bot = Brain::new();
    Mock::new(map, bot)
}

#[macroquad::main(window_conf)]
pub async fn main() {
    let mut mock = setup_mock();

    println!("==== SIM ====");

    loop {
        if mock.check_crashed() {
            mock = setup_mock()
        }

        clear_background(LIGHTGRAY);
        mock.simulate(true);
        next_frame().await
    }
}
