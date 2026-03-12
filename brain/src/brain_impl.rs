extern crate bus;
extern crate communication;
extern crate movement;
extern crate planet;

use bus::bus::{BotMovementStatus, BusIntent, BusState};
use bus::cmp::*;
use bus::markers::*;
use bus::pipeline_impl::Pipeline;
use communication::communication_impl::Communication;
use movement::movement_impl::Movement;
use planet::planet_impl::Planet;
use std::time;

pub const INTERVAL_FREQ: time::Duration = time::Duration::from_millis(10);

pub struct Brain {
    pub state: BusState,
    pub intent: BusIntent,
    pub m: Movement,
    pub c: Communication,
    pub p: Planet,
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
        m.setup();

        let mut c = Communication::new();
        c.subscribe_explorer().unwrap();

        let p = Planet::new();
        let mut state = BusState::default();
        // state.communication_status.send_ready = true;
        // state.communication_status.send_test_planet = true;
        // state.communication_status.receive_message = true;
        state.communication_status.subscribe_planet = false;
        // state.communication_status.send_path = Some(MessagePath {
        //     start: ((5, 0), Direction::North),
        //     end: ((5, 1), Direction::East),
        //     weight: 5,
        // });
        // state.communication_status.send_path_select = Some(MessagePathSelect {
        //     start: ((5, 1), Direction::North),
        // });

        // state.movement_status = BotMovementStatus::ScanningNode;
        state.movement_status = BotMovementStatus::PathFollow;

        let planet_name = "Mebi".as_bytes();
        state.init.name[..planet_name.len()].copy_from_slice(planet_name);

        Self {
            state,
            intent: BusIntent::default(),
            m,
            c,
            p,
        }
    }

    pub fn get_remaining_time(&mut self, t: time::Duration) -> time::Duration {
        let dt = INTERVAL_FREQ.saturating_sub(t);
        if dt == time::Duration::from_secs(0) {
            println!(
                "[Warning] Interval frequency not met by {} ms",
                t.saturating_sub(INTERVAL_FREQ).as_millis()
            )
        }

        dt
    }

    pub fn update(&mut self) {
        let pipe = Pipeline::start(self.state, self.intent);
        let t = time::Instant::now();

        let pipe = self.c.receive_and_handle(pipe);
        let pipe = self.p.update(pipe);
        let pipe = self.c.test_planet(pipe);
        let pipe = self.c.send_ready(pipe);
        let pipe = self.c.send_path(pipe);
        let pipe = self.c.send_path_select(pipe);
        let _t1 = time::Instant::now() - t;
        let pipe = self.m.read_sensors(pipe);
<<<<<<< Updated upstream
        let _t2 = time::Instant::now() - t;
=======
        let t2 = time::Instant::now() - t;
>>>>>>> Stashed changes
        let pipe = self.m.path_follow_start(pipe);
        let pipe = self.m.follow_line(pipe);
        let _t3 = time::Instant::now() - t;
        let pipe = self.m.center_node(pipe);
        let _t4 = time::Instant::now() - t;
        let pipe = self.m.scan_nodes(pipe);
        let _t5 = time::Instant::now() - t;
        let pipe = self.m.turn_around(pipe);
        let _t6 = time::Instant::now() - t;
        let pipe = self.m.update_odometry(pipe);
        let _t7 = time::Instant::now() - t;
        let pipe = self.execute(pipe);

        // println!("Took {:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?}", t1, t2, t3, t4, t5, t6, t7);

        self.state = pipe.state;
        self.intent = pipe.intent;
    }

    fn execute<M /*I1, I2, I3, I4, I5, I6, I7, I8*/>(
        &mut self,
        p: Pipeline<M>,
    ) -> Pipeline<(BrainExecute, M)>
    where
        M: NotIn<BrainExecute>, /*+ Contains<CommSendReady, I1>
                                + Contains<CommPath, I2>
                                + Contains<CommPathSelect, I3>
                                + Contains<MoveFollowLine, I4>
                                + Contains<MoveScanNode, I5>
                                + Contains<MoveTurnAround, I6>
                                + Contains<MoveTurnAround, I7>
                                + Contains<MovePathFollowStart, I8>
                                */
    {
        Pipeline::resolve(p)
    }
}
