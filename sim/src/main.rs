mod mock_impl;
mod mockmap_impl;
mod mockmap_parser;

#[cfg(test)]
mod tests;

extern crate brain;

use brain::brain_impl::Brain;
use macroquad::prelude::*;
use mock_impl::{Mock, SIMULATION_FACTOR};
use mockmap_impl::MockMap;
use std::{thread, time};

const SKIP_TIME: time::Duration = time::Duration::from_secs(0 / SIMULATION_FACTOR as u64);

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
    map.parse("Boseman", None);
    // map.parse("Fassaden-M2", None);
    // map.parse("ExMeNowtor-Pro", None);

    let bot = Brain::new();
    Mock::new(map, bot)
}

#[macroquad::main(window_conf)]
pub async fn main() {
    let mut mock = setup_mock();
    let mut sim_start_t = time::Instant::now() - SKIP_TIME;

    println!("==== SIM ====");

    loop {
        if mock.check_crashed() {
            mock = setup_mock();
            sim_start_t = time::Instant::now() - SKIP_TIME;
        }

        clear_background(Color {
            r: 0.08,
            g: 0.08,
            b: 0.08,
            a: 1.,
        });

        while (sim_start_t + (mock.get_simualtion_time() / SIMULATION_FACTOR))
            < time::Instant::now()
        {
            mock.simulate(false);
        }

        mock.simulate(true);

        next_frame().await;

        let left_time =
            sim_start_t + (mock.get_simualtion_time() / SIMULATION_FACTOR) - time::Instant::now();
        if left_time > time::Duration::from_secs(0) {
            thread::sleep(left_time);
        }
    }
}
