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
        let now = Instant::now();
        let dt = now - t;
        t = now;

        brain.get_remaining_time(dt);
        brain.update(dt);
    }
}
