mod mock_impl;
mod mockmap_impl;
mod mockmap_parser;

#[cfg(test)]
mod tests;

extern crate brain;

use brain::brain_impl::Brain;
use macroquad::prelude::*;
use mock_impl::{Mock, SIMULATION_FREQ};
use mockmap_impl::MockMap;
use std::time;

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
    map.parse("Mebi");
    // map.parse("Leinad");
    // map.parse("Boseman");

    let bot = Brain::new();
    Mock::new(map, bot)
}

#[macroquad::main(window_conf)]
pub async fn main() {
    let mut mock = setup_mock();
    let mut sim_t = time::Instant::now();

    println!("==== SIM ====");

    loop {
        if mock.check_crashed() {
            mock = setup_mock();
            sim_t = time::Instant::now();
        }

        clear_background(LIGHTGRAY);

        while (sim_t + SIMULATION_FREQ) < time::Instant::now() {
            mock.simulate(false);
            sim_t += SIMULATION_FREQ;
        }

        mock.simulate(true);
        sim_t += SIMULATION_FREQ;

        next_frame().await
    }
}
