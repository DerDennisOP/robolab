use ev3dev_lang_rust::motors::{LargeMotor, MotorPort};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MotorSide {
    Left = 0,
    Right = 1,
    Both = 2,
}

pub trait BotMotor {
    fn setup(&mut self);
    fn set_speed(&mut self, speed: i32, side: MotorSide);
    fn get_speed(&mut self) -> (i32, i32);
    fn stop(&mut self, side: MotorSide);
}

#[derive(Debug, Clone)]
pub struct Motors {
    motor_left: LargeMotor,
    motor_right: LargeMotor,
}

impl Motors {
    pub fn new() -> Self {
        Self {
            motor_left: LargeMotor::get(MotorPort::OutA).unwrap(),
            motor_right: LargeMotor::get(MotorPort::OutD).unwrap(),
        }
    }
}

impl BotMotor for Motors {
    fn setup(&mut self) {
        self.motor_left
            .set_stop_action(LargeMotor::STOP_ACTION_BRAKE)
            .unwrap();

        self.motor_right
            .set_stop_action(LargeMotor::STOP_ACTION_BRAKE)
            .unwrap();

        self.motor_left.set_speed_sp(1050).unwrap();
        self.motor_right.set_speed_sp(1050).unwrap();
    }

    fn set_speed(&mut self, speed: i32, side: MotorSide) {
        if side == MotorSide::Left || side == MotorSide::Both {
            self.motor_left.set_duty_cycle_sp(speed).unwrap();
            self.motor_left.run_forever().unwrap();
        }

        if side == MotorSide::Right || side == MotorSide::Both {
            self.motor_right.set_duty_cycle_sp(speed).unwrap();
            self.motor_right.run_forever().unwrap();
        }
    }

    fn get_speed(&mut self) -> (i32, i32) {
        let left_speed = self.motor_left.get_speed_sp().unwrap();
        let right_speed = self.motor_right.get_speed_sp().unwrap();

        (left_speed, right_speed)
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
        if side == MotorSide::Left || side == MotorSide::Both {
            self.motor_left = speed;
        }

        if side == MotorSide::Right || side == MotorSide::Both {
            self.motor_right = speed;
        }
    }

    fn get_speed(&mut self) -> (i32, i32) {
        (self.motor_left, self.motor_right)
    }

    fn stop(&mut self, side: MotorSide) {
        self.set_speed(0, side);
    }
}
