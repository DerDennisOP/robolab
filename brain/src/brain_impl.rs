extern crate communication;
extern crate movement;
extern crate planet;

use movement::movement_impl::Movement;
use std::time;

pub const INTERVAL_FREQ: f32 = 20.;

pub struct Brain {
    pub last_t: time::Instant,
    pub m: Movement,
    // pub c: Communication,
    // pub p: Planet,
}

impl Default for Brain {
    fn default() -> Self {
        Self::new()
    }
}

impl Brain {
    pub fn new() -> Self {
        let mut m = Movement::new();
        m.sensor.set_delta_t(1. / INTERVAL_FREQ);

        Self {
            last_t: time::Instant::now(),
            m,
        }
    }

    pub fn get_remaining_time(&mut self) -> time::Duration {
        let max_t = time::Duration::from_secs((1. / INTERVAL_FREQ).round() as u64);

        let t = time::Instant::now();
        let mut dt = self.last_t - t;

        dt = max_t - dt;

        if dt < time::Duration::from_secs(0) {
            println!("[Warning] Interval frequency not met by {} ms", dt.as_millis())
        }

        dt = dt.max(time::Duration::from_secs(0));

        self.last_t = t;

        dt
    }

    pub fn update(&mut self) {
        self.m.follow_line();
    }
}
