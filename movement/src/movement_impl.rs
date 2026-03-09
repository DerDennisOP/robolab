<<<<<<< Updated upstream
use bus::bus_impl::{BusIntent, BusState};
=======
use robolab_bot_base::{RlMovement, movement::BotMovement};
use bus::markers::MoveFollowLine;
use bus::pipeline_impl::Pipeline;
>>>>>>> Stashed changes
use bus::cmp::*;
use bus::markers::MoveMotor;
use bus::pipeline_impl::{PipeStep, Pipeline};
use robolab_bot_base::{RlMovement, movement::BotMovement};
use std::marker::PhantomData;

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

#[cfg(feature = "hardware")]
type BotMotors = Motors;
#[cfg(feature = "hardware")]
type BotSensors = Sensors;

#[cfg(not(feature = "hardware"))]
type BotMotors = MockMotors;
#[cfg(not(feature = "hardware"))]
type BotSensors = MockSensor;

#[derive(RlMovement)]
pub struct Movement {
    pub motors: Box<dyn BotMotor>,
    pub sensor: Box<dyn BotSensor>,
    //error_vec: Vec<i32>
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
        self.follow_line();
        None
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
    pub fn move_on_line<M>(&mut self, p: Pipeline<M>) -> Pipeline<(MoveFollowLine, M)>
    where M: NotIn<MoveFollowLine> {
        let line = self.sensor.read_rgb();
        match line {
            _ if (line.0 + line.1 + line.2) >= 700 => self.correct(),
            _ => self.fw(),
        };

        Pipeline::resolve(p)
    }
    pub fn follow_line(&mut self) {
        let line = self.sensor.read_rgb();
        self.fw();
        /*
        match line {
            _ if (line.0 + line.1 + line.2) >= 700 => self.correct(),
            _ => self.fw(),
        };*/
    }
    pub fn fw(&mut self) {
        let untergrund_rgb = self.sensor.read_rgb();
        let istwert = untergrund_rgb.0 + untergrund_rgb.1 + untergrund_rgb.2;
        let sollwert = 463; //(fake) L von Kante ((Weiß_L + Schwarz_L) /2)
        let error: f64 = (sollwert - istwert) as f64; //error soll null werden, damit pid 0° wird | linksbündig [-359, 359]

        let zielstärke_l: i32 = 50; //23 pro 10s | 8% schlechter
        let zielstärke_r: i32 = 46; //25 pro 10s | -8%, damit äqui
        let K_p: f64 = -0.07; //m - in y = mx | (change in y)/(change in x) = (change in turnmodus?)/(change in error)
        let K_i: f64 = 0.0;
        let K_d: f64;
        //let pid = K_p * error + K_i * sum(vec(error_n-1, error_n-2, ...)) + K_d *
        let deg: i32 = (K_p * error + K_i).round() as i32;
        let speed_l: i32 = zielstärke_l + deg;
        let speed_r: i32 = zielstärke_r - deg;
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
