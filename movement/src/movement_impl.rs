use robolab_bot_base::{RlMovement, movement::BotMovement};
use bus::markers::MoveFollowLine;
use bus::pipeline_impl::Pipeline;
use bus::cmp::*;


#[allow(unused_imports)]
use tracing::{debug, error, info, trace, warn};

#[cfg(feature = "hardware")]
extern crate ev3dev_lang_rust;

#[allow(unused_imports)]
use crate::motor::{BotMotor, MockMotors, MotorSide};

#[cfg(feature = "hardware")]
use crate::motor::Motors;

#[allow(unused_imports)]
use crate::sensors::{BotSensor, MockSensor};

#[cfg(feature = "hardware")]
use crate::sensors::Sensors;

use std::{thread, time::Duration};

use std::fs::File;
use std::io::Write;

use std::io;
use std::ptr;

#[cfg(feature = "hardware")]
type BotMotors = Motors;
#[cfg(feature = "hardware")]
type BotSensors = Sensors;

#[cfg(not(feature = "hardware"))]
type BotMotors = MockMotors;
#[cfg(not(feature = "hardware"))]
type BotSensors = MockSensor;
#[derive(Debug, Clone)]
struct ErrorVec {
    last_error: i32,
    sum: f64,
}

#[derive(RlMovement)]
pub struct Movement {
    pub motors: Box<dyn BotMotor>,
    pub sensor: Box<dyn BotSensor>,
    error_vec: ErrorVec,
}

impl Default for Movement {
    fn default() -> Self {
        Self::new()
    }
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
        _start_direction: robolab_bot_base::planet::Direction,
    ) -> Option<Vec<robolab_bot_base::movement::OdometryData>> {
        self.fw();
        None
    }
}

impl Movement {
    pub fn new() -> Self {
        let mut motors = Box::new(BotMotors::new());
        motors.setup();

        let mut sensor = Box::new(BotSensors::new());
        sensor.setup();

        let mut error_vec = ErrorVec {
            last_error: 0,
            sum: 0.0,
        };
        //Self::write();

        Self {
            motors,
            sensor,
            error_vec,
        }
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
            let rgb: (i32, i32, i32) = self.sensor.read_rgb();
            let rgb_str = format!("{} {} {}\n", rgb.0, rgb.1, rgb.2);
            file.write_all(rgb_str.as_bytes());

            thread::sleep(Duration::from_millis(200));
        }
    }
    pub fn follow_line<M>(&mut self, p: Pipeline<M>) -> Pipeline<(MoveFollowLine, M)>
    where M: NotIn<MoveFollowLine> {
        self.fw(); //irgendwann da reinpasten

        Pipeline::resolve(p)
    }

    pub fn fw(&mut self) {
        let untergrund_rgb = self.sensor.read_rgb();
        let istwert = untergrund_rgb.0 + untergrund_rgb.1 + untergrund_rgb.2;
        let sollwert = 463; //(fake) L von Kante ((Weiß_L + Schwarz_L) /2)

        let error = (sollwert - istwert) as f64; //error soll null werden, damit pid 0° wird | linksbündig [-359, 359]
        //        println!("Error: {error}");
        let zielstärke_l: i32 = 25; //23 pro 10s | 8% schlechter
        let zielstärke_r: i32 = 23; //25 pro 10s | -8%, damit äqui

        let K_d: i32;

        //Proportional
        let K_p: f64 = -0.02; //m - in y = mx | (change in y)/(change in x) = (change in turnmodus?)/(change in error) | um 8 >> (-0.07)
        let p: i32 = (K_p * error).round() as i32;

        //Integral
        let K_i: f64 = -0.02; //-0.0014: 2^15 nah an -46
        match error {
            0.0 =>  self.error_vec.sum = 0.0,
            _ if error < 0.0 => self.error_vec.sum = 0.0,
            _ => self.error_vec.sum += error,
        };

        let i: i32 = (K_i * self.error_vec.sum).round() as i32; //) >> 18

        //let pid = K_p * error + K_i * sum(vec(error_n-1, error_n-2, ...)) + K_d *
        let deg = p + i;
        println!("Degree: {deg}");
        let speed_l: i32 = zielstärke_l - deg;
        let speed_r: i32 = zielstärke_r + deg;
        self.motors.set_speed(speed_l, MotorSide::Left);
        self.motors.set_speed(speed_r, MotorSide::Right);
    }
    pub fn correct(&mut self) {
        println!("Korrektion");
        let orientation = self.get_orientation();
        self.motors.stop(MotorSide::Both);
    }
    pub fn get_orientation(&mut self) -> i32 {
        self.sensor.read_orientation()
    }
    pub fn scan_nodes() {}
}
