extern crate bus;
extern crate communication;
extern crate movement;
extern crate planet;

use bus::bus_impl::BusState;
use bus::cmp::*;
use bus::markers::*;
use bus::pipeline_impl::Pipeline;
use communication::communication_impl::Communication;
use movement::movement_impl::Movement;
use planet::planet_impl::Planet;
use std::time;

pub const INTERVAL_FREQ: time::Duration = time::Duration::from_millis(5);

pub struct Brain {
    pub last_t: time::Instant,
    pub state: BusState,
    pub m: Movement,
    pub c: Communication,
    pub p: Planet,
    first: i32
}

impl Default for Brain {
    fn default() -> Self {
        Self::new()
    }
}

impl Brain {
    pub fn new() -> Self {
        let mut m = Movement::new();
        m.sensor.set_delta_t(INTERVAL_FREQ);

        let mut c = Communication::new();
        c.subscribe_explorer().unwrap();

        let p = Planet::new();
        let mut state = BusState::default();
        state.communication_status.send_ready = true;
        state.communication_status.send_test_planet = true;
        state.movement_status = bus::bus_enum::BotMovementStatus::ScanningNode;

        state.planet_name = "Mebi".to_string();

        Self {
            last_t: time::Instant::now(),
            state,
            m,
            c,
            p,
            first: 0,
        }
    }

    pub fn get_remaining_time(&mut self) -> time::Duration {
        let t = time::Instant::now();
        let mut dt = self.last_t - t;

        dt = INTERVAL_FREQ - dt;

        if dt < time::Duration::from_secs(0) {
            println!(
                "[Warning] Interval frequency not met by {} ms",
                dt.as_millis()
            )
        }

        dt = dt.max(time::Duration::from_secs(0));

        self.last_t = t;

        dt
    }

    pub fn update(&mut self) {
        self.first += 1;
        if self.first < 60 {
            self.m.motors.set_speed(100, movement::motor::MotorSide::Both);
            return
        } else if self.first == 60{
            self.m.motors.set_speed(0, movement::motor::MotorSide::Both);
            return
        }

        let pipe = Pipeline::start(self.state.clone());
        //let pipe = self.c.receive_and_handle(pipe);
        //let pipe = self.p.update(pipe);
        //let pipe = self.c.test_planet(pipe);
        //let pipe = self.c.send_ready(pipe);
        //let pipe = self.c.send_path(pipe);
        //let pipe = self.c.send_path_select(pipe);
        let pipe = self.m.follow_line(pipe);
        let pipe = self.m.scan_nodes(pipe);
        let pipe = self.execute(pipe);
        self.state = pipe.state;
    }

    fn execute<M, /*I1, I2, I3, I4, I5*/>(&mut self, p: Pipeline<M>) -> Pipeline<(BrainExecute, M)>
    where
        M: NotIn<BrainExecute>
            /*+ Contains<CommSendReady, I1>
            + Contains<CommPath, I2>
            + Contains<CommPathSelect, I3>
            + Contains<MoveFollowLine, I4>
            + Contains<MoveScanNode, I5>*/,
    {
        Pipeline::resolve(p)
    }
}
