extern crate bus;
extern crate communication;
extern crate movement;
extern crate planet;

use bus::bus::{BusIntent, BusState, BotMovementStatus};
use bus::cmp::*;
use bus::markers::*;
use bus::pipeline_impl::Pipeline;
use communication::communication_impl::Communication;
use movement::movement_impl::Movement;
use planet::planet_impl::Planet;
use std::time;

pub const INTERVAL_FREQ: time::Duration = time::Duration::from_millis(20);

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
        m.setup();

        let mut c = Communication::new();
        c.subscribe_explorer().unwrap();

        let p = Planet::new();
        let mut state = BusState::default();
        // state.communication_status.send_ready = true;
        // state.communication_status.send_test_planet = true;
        // state.communication_status.receive_message = true;
        // state.communication_status.subscribe_planet = false;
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

        let planet_name = "Mebi-T20".as_bytes();
        state.init.name[..planet_name.len()].copy_from_slice(planet_name);

        Self {
            state,
            intent: BusIntent::default(),
            m,
            c,
            p,
        }
    }

    pub fn get_remaining_time(&mut self, t: time::Duration) {
        if t > INTERVAL_FREQ {
            println!(
                "[Warning] Interval frequency not met by {} ms",
                t.saturating_sub(INTERVAL_FREQ).as_millis()
            );
        }
    }

    pub fn update(&mut self, dt: time::Duration) {
        self.m.sensor.set_delta_t(dt);

        let pipe = Pipeline::start(self.state, self.intent)
            .then(|p| self.c.receive_and_handle(p))
            .then(|p| self.p.update(p))
            .then(|p| self.c.test_planet(p))
            .then(|p| self.c.send_ready(p))
            .then(|p| self.c.send_path(p))
            .then(|p| self.c.send_path_select(p))
            .then(|p| self.c.send_target_message(p))
            .then(|p| self.m.read_sensors(p))
            .then(|p| self.m.path_follow_start(p))
            .then(|p| self.m.follow_line(p))
            .then(|p| self.m.center_node(p))
            .then(|p| self.m.scan_nodes(p))
            .then(|p| self.m.turn_around(p))
            .then(|p| self.m.update_odometry(p))
            .then(|p| self.execute(p));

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
