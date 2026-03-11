extern crate bus;
extern crate communication;
extern crate movement;
extern crate planet;

use bus::bus::{BotMovementStatus, BusIntent, BusState, MessagePath, MessagePathSelect};
use bus::cmp::*;
use bus::markers::*;
use bus::pipeline_impl::Pipeline;
use communication::communication_impl::Communication;
use movement::movement_impl::Movement;
use planet::planet_impl::Planet;
use robolab_bot_base::planet::Direction;
use std::time;

pub const INTERVAL_FREQ: time::Duration = time::Duration::from_millis(10);

pub struct Brain {
    pub state: BusState,
    pub intent: BusIntent,
    pub m: Movement,
    pub c: Communication,
    pub p: Planet,
    first: i32,
    turn: bool,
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
        state.communication_status.send_ready = true;
        state.communication_status.send_test_planet = true;
        // state.communication_status.receive_message = true;
        state.communication_status.subscribe_planet = false;
        state.communication_status.send_path = Some(MessagePath {
            start: ((5, 0), Direction::North),
            end: ((5, 1), Direction::East),
            weight: 5,
        });
        state.communication_status.send_path_select = Some(MessagePathSelect {
            start: ((5, 1), Direction::North),
        });

        // state.movement_status = BotMovementStatus::ScanningNode;
        state.movement_status = BotMovementStatus::PathFollow;

        let planet_name = "Fassaden-M4".as_bytes();
        state.init.name[..planet_name.len()].copy_from_slice(planet_name);

        Self {
            state,
            intent: BusIntent::default(),
            m,
            c,
            p,
            first: 0,
            turn: false,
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
        /*
        self.first += 1;
        if self.first < 30 && !self.turn {
            self.m
                .motors
                .set_speed(100, movement::motor::MotorSide::Both);
            return;
        } else if self.first == 30 && !self.turn {
            self.m.motors.set_speed(0, movement::motor::MotorSide::Both);
            return;
        } */

        // if self.first < 65 && self.turn {
        //     self.m
        //         .motors
        //         .set_speed(100, movement::motor::MotorSide::Right);
        //     return;
        // } else if self.first == 65 && self.turn {
        //     self.m.motors.set_speed(0, movement::motor::MotorSide::Both);
        //     self.state.movement_status = BotMovementStatus::PathFollow;
        //     return;
        // }

        let pipe = Pipeline::start(self.state, self.intent);
        let pipe = self.c.receive_and_handle(pipe);
        let pipe = self.p.update(pipe);
        //let pipe = self.c.test_planet(pipe);
        // let mut pipe = self.c.send_ready(pipe);
        //let pipe = self.c.send_path(pipe);
        // let pipe = self.c.send_path_select(pipe);
        let pipe = self.m.read_sensors(pipe);
        let pipe = self.m.follow_line(pipe);
        let pipe = self.m.scan_nodes(pipe);
        let pipe = self.m.turn_around(pipe);
        let pipe = self.execute(pipe);

        self.state = pipe.state;
        self.intent = pipe.intent;
    }

    fn execute<M /*I1, I2, I3, I4, I5, I6*/>(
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
                                */
    {
        if self.state.movement_status == BotMovementStatus::Idle && self.first > 100 {
            self.first = 0;
            self.turn = true;
        }

        Pipeline::resolve(p)
    }
}
