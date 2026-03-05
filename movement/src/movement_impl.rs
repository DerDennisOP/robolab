use robolab_bot_base::{RlMovement, movement::BotMovement};
#[allow(unused_imports)]
use tracing::{debug, error, info, trace, warn};

extern crate ev3dev_lang_rust;

use ev3dev_lang_rust::Ev3Result;
use ev3dev_lang_rust::motors::{LargeMotor, MotorPort};

use std::{thread, time::Duration};

/// Contains the hardware (motors, sensors) of the robot and
/// also provides calculation methods for "Odometry"
#[derive(Debug, Clone, RlMovement)]
pub(super) struct Movement;

impl BotMovement for Movement {
    // WARN: DO NOT EDIT FUNCTION SIGNATURE.
    // You can edit the body of this function however you want but the function signature MUST NOT be changed.
    fn scan_nodes(&mut self) -> [Option<robolab_bot_base::planet::Direction>; 4] {
        unimplemented!("Movement::scan_nodes")
    }

    // WARN: DO NOT EDIT FUNCTION SIGNATURE.
    // You can edit the body of this function however you want but the function signature MUST NOT be changed.
    fn follow_line(
        &mut self,
        start_direction: robolab_bot_base::planet::Direction,
    ) -> Option<Vec<robolab_bot_base::movement::OdometryData>> {
        unimplemented!("Movement::follow_line(start_direction={start_direction:?}")
    }
}

impl Movement {
    pub fn new() -> Self {
        let large_motor_d = LargeMotor::get(MotorPort::OutD).unwrap();
        let large_motor_a = LargeMotor::get(MotorPort::OutA).unwrap();
        large_motor_a
            .set_stop_action(LargeMotor::STOP_ACTION_BRAKE)
            .unwrap();
        large_motor_a.set_speed_sp(1050).unwrap();
        large_motor_a.set_duty_cycle_sp(100).unwrap();
        large_motor_a.run_forever().unwrap();
        thread::sleep(Duration::from_secs(3));
        large_motor_a.stop().unwrap();

        Self
    }
}
