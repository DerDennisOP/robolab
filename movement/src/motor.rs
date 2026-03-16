#[cfg(feature = "hardware")]
use ev3dev_lang_rust::motors::{LargeMotor, MotorPort};

const MOTOR_BASE_SPEED: i32 = 1050;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotorSide {
    Left = 0,
    Right = 1,
    Both = 2,
}

pub trait BotMotor {
    fn setup(&mut self);
    fn set_speed(&mut self, speed: i32, side: MotorSide);
    fn set_speed_unsafe(&mut self, speed_l: i32, speed_r: i32);
    fn get_speed(&mut self) -> (i32, i32);
    fn read_rotations(&mut self) -> (i32, i32);
    fn simulate_rotations(&mut self, rotations: (i32, i32));
    fn stop(&mut self, side: MotorSide);
}

#[cfg(feature = "hardware")]
#[derive(Debug, Clone)]
pub struct Motors {
    motor_left: LargeMotor,
    motor_right: LargeMotor,
    part_rot: i32,
}

#[cfg(feature = "hardware")]
impl Default for Motors {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(feature = "hardware")]
impl Motors {
    pub fn new() -> Self {
        Self {
            motor_left: LargeMotor::get(MotorPort::OutD).unwrap(),
            motor_right: LargeMotor::get(MotorPort::OutA).unwrap(),
            part_rot: 1,
        }
    }
}

#[cfg(feature = "hardware")]
impl BotMotor for Motors {
    fn setup(&mut self) {
        self.motor_left
            .set_stop_action(LargeMotor::STOP_ACTION_BRAKE)
            .unwrap();

        self.motor_right
            .set_stop_action(LargeMotor::STOP_ACTION_BRAKE)
            .unwrap();

        self.motor_left.set_speed_sp(MOTOR_BASE_SPEED).unwrap();
        self.motor_right.set_speed_sp(MOTOR_BASE_SPEED).unwrap();

        self.motor_left.set_ramp_up_sp(0).unwrap();
        self.motor_right.set_ramp_down_sp(0).unwrap();

        self.set_speed(0, MotorSide::Both);

        self.motor_left.run_direct().unwrap();
        self.motor_right.run_direct().unwrap();

        self.part_rot = self.motor_left.get_count_per_rot().unwrap() >> 3;
    }

    fn set_speed(&mut self, speed: i32, side: MotorSide) {
        let speed = speed.clamp(-100, 100);

        if side == MotorSide::Left || side == MotorSide::Both {
            self.motor_left.set_duty_cycle_sp(speed).unwrap();
            self.motor_left.set_duty_cycle_sp(speed).unwrap();
            self.motor_left.set_duty_cycle_sp(speed).unwrap();
        }

        if side == MotorSide::Right || side == MotorSide::Both {
            self.motor_right.set_duty_cycle_sp(speed).unwrap();
            self.motor_right.set_duty_cycle_sp(speed).unwrap();
            self.motor_right.set_duty_cycle_sp(speed).unwrap();
        }
    }

    fn set_speed_unsafe(&mut self, speed_l: i32, speed_r: i32) {
        self.motor_left.set_duty_cycle_sp(speed_l).unwrap();

        self.motor_right.set_duty_cycle_sp(speed_r).unwrap();
    }

    fn get_speed(&mut self) -> (i32, i32) {
        let left_speed = self.motor_left.get_duty_cycle_sp().unwrap();
        let right_speed = self.motor_right.get_duty_cycle_sp().unwrap();

        (left_speed, right_speed)
    }

    fn read_rotations(&mut self) -> (i32, i32) {
        let read_rotation = |motor: &LargeMotor| -> i32 {
            let position = motor.get_position().unwrap();

            position * 10 / self.part_rot
        };

        let left_rotations = read_rotation(&self.motor_left);
        let right_rotations = read_rotation(&self.motor_right);

        (left_rotations, right_rotations)
    }

    fn simulate_rotations(&mut self, _rotations: (i32, i32)) {
        panic!("Should not simulate Rotations on real motor");
    }

    fn stop(&mut self, side: MotorSide) {
        if side == MotorSide::Left || side == MotorSide::Both {
            self.motor_left.stop().unwrap();
        }

        if side == MotorSide::Right || side == MotorSide::Both {
            self.motor_right.stop().unwrap();
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct MockMotors {
    pub motor_left: i32,
    pub motor_right: i32,
    pub motor_rotations: (i32, i32),
    active: bool,
}

impl MockMotors {
    pub fn new() -> Self {
        Self {
            ..Default::default()
        }
    }
}

impl BotMotor for MockMotors {
    fn setup(&mut self) {
        if self.active {
            panic!("Motors should not be active");
        }

        self.active = true;
    }

    fn set_speed(&mut self, speed: i32, side: MotorSide) {
        let speed = speed.clamp(-100, 100) * MOTOR_BASE_SPEED / 1050;

        if side == MotorSide::Left || side == MotorSide::Both {
            self.motor_left = speed;
        }

        if side == MotorSide::Right || side == MotorSide::Both {
            self.motor_right = speed;
        }
    }

    fn set_speed_unsafe(&mut self, speed_l: i32, speed_r: i32) {
        let speed_l = speed_l.clamp(-100, 100) * MOTOR_BASE_SPEED / 1050;
        self.motor_left = speed_l;

        let speed_r = speed_r.clamp(-100, 100) * MOTOR_BASE_SPEED / 1050;
        self.motor_right = speed_r;
    }

    fn get_speed(&mut self) -> (i32, i32) {
        (self.motor_left, self.motor_right)
    }

    fn read_rotations(&mut self) -> (i32, i32) {
        self.motor_rotations
    }

    fn simulate_rotations(&mut self, rotations: (i32, i32)) {
        self.motor_rotations = (rotations.0 * 10, rotations.1 * 10);
    }

    fn stop(&mut self, side: MotorSide) {
        self.set_speed(0, side);
    }
}
