use ev3dev_lang_rust::motors::{LargeMotor, MotorPort};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MotorSide {
    Left = 0,
    Right = 1,
    Both = 2,
}

pub trait BotMotor {
    fn setup(&mut self);
    fn set_speed(&mut self, speed: i64, side: MotorSide);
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
        
    }

    fn set_speed(&mut self, speed: i64, side: MotorSide) {
        
    }

    fn stop(&mut self, side: MotorSide) {
        
    }
}

#[derive(Debug, Clone, Default)]
pub struct MockMotors {
    motor_left: i64,
    motor_right: i64,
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

    fn set_speed(&mut self, speed: i64, side: MotorSide) {
        if side == MotorSide::Left || side == MotorSide::Both {
            self.motor_left = speed;
        }

        if side == MotorSide::Right || side == MotorSide::Both {
            self.motor_right = speed;
        }
    }

    fn stop(&mut self, side: MotorSide) {
        self.set_speed(0, side);
    }
}
