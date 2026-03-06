use ev3dev_lang_rust::motors::{LargeMotor, MotorPort};

pub enum MotorSide {
    Left = 0,
    Right = 1,
    Both = 2,
}

pub trait BotMotor {
    fn setup(&mut self);
    fn set_motor_speed(&mut self, speed: i64, side: MotorSide);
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

    fn set_motor_speed(&mut self, speed: i64, side: MotorSide) {
        
    }

    fn stop(&mut self, side: MotorSide) {
        
    }
}
