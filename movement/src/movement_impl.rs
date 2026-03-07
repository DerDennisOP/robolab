use robolab_bot_base::{RlMovement, movement::BotMovement};
#[allow(unused_imports)]
use tracing::{debug, error, info, trace, warn};

extern crate ev3dev_lang_rust;
//non native imports
#[allow(unused_imports)]
use crate::motor::{BotMotor, MockMotors, MotorSide, Motors};
use crate::sensors::{BotSensor, Color, MockSensor, Sensors};

use std::{thread, time::Duration};

use std::fs::File;
use std::io::Write;

use std::io;

use ev3dev_lang_rust::sensors::GyroSensor;

#[cfg(not(feature = "mock"))]
type BotMotors = Motors;
#[cfg(not(feature = "mock"))]
type BotSensors = Sensors;

#[cfg(feature = "mock")]
type BotMotors = MockMotors;
#[cfg(feature = "mock")]
type BotSensors = MockLaser;

#[derive(RlMovement)]
pub(super) struct Movement {
    motors: Box<dyn BotMotor>,
    sensor: Box<dyn BotSensor>,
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
        let mut motors = Box::new(BotMotors::new());
        motors.setup();
        let mut sensor = Box::new(BotSensors::new());
        sensor.setup();

        //Self::write();

        Self { motors, sensor }
    }
    pub fn get_color(&mut self) -> (i32, i32, i32) {
        self.sensor.read_rgb()
    }
    pub fn write(&mut self) {
        //schreibt nicht einsehbare .txt auf den bot
        println!("Welche farbe kalibrieren? [rot, blau, schwarz, weiss]: ");
        let mut farbe = String::new();
        io::stdin()
            .read_line(&mut farbe)
            .expect("Konnte nicht gelesen werden");
        let path = format!("{}.txt", farbe.trim());
        let mut file = File::create(path).unwrap();

        for _ in 1..=100 {
            let rgb: (i32, i32, i32) = self.get_color();
            let rgb_str = format!("{} {} {}\n", rgb.0, rgb.1, rgb.2);
            file.write_all(rgb_str.as_bytes());

            thread::sleep(Duration::from_millis(200));
        }
    }
    pub fn follow_line(&mut self) {
        let line = self.get_color();
        match line {
            _ if ((149 <= line.0) && (line.0 <= 155))
                && ((231 <= line.1) && (line.1 <= 235))
                && ((114 <= line.2) && (line.2 <= 119)) =>
            {
                self.fw()
            }
            _ => self.correct(),
        };
    }
    pub fn fw(&mut self) {
        self.motors.set_speed(100, MotorSide::Both);
        thread::sleep(Duration::from_secs(60));
        self.motors.stop(MotorSide::Both);
    }
    pub fn bw(&mut self) {}
    pub fn correct(&mut self) {
        let orientation = self.get_orientation();
    }
    pub fn get_orientation(&mut self) -> i32 {
        self.sensor.read_orientation()
    }
    pub fn scan_nodes() {}
}
