#![deny(clippy::float_arithmetic)]
#![deny(clippy::float_cmp)]

extern crate brain;

use brain::brain_impl::Brain;
use robolab_bot_base::setup;
use std::time::Instant;

pub fn main() {
    setup::init_logging();
    setup::write_pidfile();
    println!("==== BOT ====");

    let mut brain = Brain::new();

    let mut t = Instant::now();
    loop {
        brain.update();

        let t_now = Instant::now();
        let t_sleep = brain.get_remaining_time(t_now - t);
        std::thread::sleep(t_sleep);

        t = Instant::now();
    }
}
