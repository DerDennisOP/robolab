use robolab_bot_base::setup;
use std::{thread, time};
use robolab_bot_base::planet::Direction;

extern crate communication;
extern crate movement;
extern crate planet;

const INTERVAL_FREQ: f32 = 20.;

pub fn get_remaining_time(last_t: time::Instant, max_t: f32) -> time::Duration {
    let mut dt = last_t - time::Instant::now();
    dt = time::Duration::from_secs(max_t.round() as u64) - dt;
    dt.max(time::Duration::from_secs(0))
}

pub fn main() {
    setup::init_logging();
    setup::write_pidfile();
    // From here on you can change whatever you want
    //let mut _c = communication::create_communication();
    let mut m = movement::create_movement();
    let mut _p = planet::create_planet();
    println!("Hello from bot!");

    let max_t = 1. / INTERVAL_FREQ;

    loop {
        let t = time::Instant::now();
        m.follow_line(Direction::North);
        thread::sleep(get_remaining_time(t, max_t));
    }

}
