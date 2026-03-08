#![deny(clippy::float_arithmetic)]
#![deny(clippy::float_cmp)]

extern crate brain;

use brain::brain_impl::Brain;
use robolab_bot_base::setup;
use std::thread;

pub fn main() {
    setup::init_logging();
    setup::write_pidfile();
    println!("==== BOT ====");

    let mut brain = Brain::new();

    loop {
        brain.update();
        thread::sleep(brain.get_remaining_time());
    }
}
