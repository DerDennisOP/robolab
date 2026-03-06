use robolab_bot_base::{RlMovement, movement::BotMovement};
#[allow(unused_imports)]
use tracing::{debug, error, info, trace, warn};

extern crate ev3dev_lang_rust;
//non native imports
use crate::motor::{BotMotor, MotorSide, Motors};
use ev3dev_lang_rust::Ev3Result;

use std::{thread, time::Duration};

use ev3dev_lang_rust::sensors::ColorSensor;

use std::fs::File;
use std::io::Write;

use std::io;
//-------------------
#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub enum Color {
    Black = 0,
    #[default]
    White = 1,
    Red = 2,
    Blue = 3,
}
//-------------------
/// Contains the hardware (motors, sensors) of the robot and
/// also provides calculation methods for "Odometry"

#[derive(Debug, Clone, RlMovement)]
pub(super) struct Movement {
    motors: Motors,
}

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
        let mut motors = Motors::new();
        motors.setup();
        //Self::write();

        Self { motors }
    }
    pub fn get_color() -> (i32, i32, i32) {
        let color_sensor = ColorSensor::find().unwrap();
        color_sensor.set_mode_rgb_raw().unwrap();
        color_sensor.get_rgb().unwrap()
    }
    pub fn write() {
        //schreibt nicht einsehbare .txt auf den bot
        println!("Welche farbe kalibrieren? [rot, blau, schwarz, weiss]: ");
        let mut farbe = String::new();
        io::stdin()
            .read_line(&mut farbe)
            .expect("Konnte nicht gelesen werden");
        let path = format!("{}.txt", farbe.trim());
        let mut file = File::create(path).unwrap();

        for _ in 1..=100 {
            let rgb: (i32, i32, i32) = Self::get_color();
            let rgb_str = format!("{} {} {}\n", rgb.0, rgb.1, rgb.2);
            file.write_all(&rgb_str.as_bytes());

            thread::sleep(Duration::from_millis(200));
        }
    }
    pub fn follow_line(&mut self) {
        let _line = Self::get_color();
        self.fw();
        self.bw();
    }
    pub fn fw(&mut self) {
        self.motors.setup();
        self.motors.set_speed(100, MotorSide::Both);
        thread::sleep(Duration::from_secs(60));
        self.motors.stop(MotorSide::Both);
    }
    pub fn bw(&mut self) {}
    pub fn scan_nodes() {}
}
