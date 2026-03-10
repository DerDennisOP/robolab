use bus::cmp::*;
use bus::markers::{MoveFollowLine, MoveScanNode};
use bus::pipeline_impl::Pipeline;
use robolab_bot_base::{RlMovement, movement::BotMovement};
use bus::bus_enum::BotMovementStatus;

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

#[derive(Default, Debug, Clone, Hash, PartialEq, Eq)]
pub enum Color {
    Black = 0,
    #[default]
    White = 1,
    Red = 2,
    Blue = 3,
}

#[derive(Debug, Clone)]
struct ErrorVec {
    last_error: i32,
    sum: i32,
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

        let error_vec = ErrorVec {
            last_error: 0,
            sum: 0,
        };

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
            file.write_all(rgb_str.as_bytes()).unwrap();

            thread::sleep(Duration::from_millis(200));
        }
    }

    pub fn follow_line<M>(&mut self, p: Pipeline<M>) -> Pipeline<(MoveFollowLine, M)>
    where
        M: NotIn<MoveFollowLine>,
    {
        if p.state.movement_status != BotMovementStatus::PathFollow{
            return Pipeline::resolve(p);
        }
        self.fw(); //irgendwann da reinpasten

        Pipeline::resolve(p)
    }

    pub fn fw(&mut self) {
<<<<<<< Updated upstream
        //sensorik gyro auslesen
        let ori = self.sensor.read_orientation();
        println!("Orientation: {ori}");

=======
        let untergrund_rgb = self.sensor.read_rgb();
        let istwert = untergrund_rgb.0 + untergrund_rgb.1 + untergrund_rgb.2;
        let sollwert = 463; //(fake) L von Kante ((Weiß_L + Schwarz_L) /2)
        let error = istwert - sollwert; //error soll null werden, damit pid 0° wird | linksbündig [-359, 359] [Schwarz, Weiß]

        //Proportional
        let k_p: i32 = 9; //m - in y = mx | (change in y)/(change in x) = (change in turnmodus?)/(change in error) | um 8 >> (-0.07) | mby 0.28 für 18 >> 6
        let p: i32 = (k_p * error) >> 8;
        println!("P: {p}");

        //Integral
        let k_i: i32 = 367; //-0.0014: 2^18 nah an -367
        self.error_vec.sum = self.error_vec.sum.saturating_add(error).clamp(-1000, 1000);
        let i: i32 = (k_i * self.error_vec.sum) >> 20;
        println!("I: {i}");

        //Derivitave
        let k_d: i32 = 18;
        let d: i32 = (k_d * (error - self.error_vec.last_error)) >> 9;
        self.error_vec.last_error = error;
        println!("D: {d}");

        //let pid = K_p * error + K_i * sum(vec(error_n-1, error_n-2, ...)) + K_d *
        let deg = p + i + d;

        let zielstärke_l: i32 = 37; //23 pro 10s | 8% schlechter
        let zielstärke_r: i32 = 34; //25 pro 10s | -8%, damit äqui
        let speed_l: i32 = zielstärke_l + deg;
        let speed_r: i32 = zielstärke_r - deg;

        self.motors.set_speed(speed_l, MotorSide::Left);
        self.motors.set_speed(speed_r, MotorSide::Right);
    }

    pub fn fw2(&mut self) {
>>>>>>> Stashed changes
        let (r, g, b) = self.sensor.read_rgb();
        let istwert = r + g + b;
        const SOLLWERT: i32 = 463; //(fake) L von Kante ((Weiß_L + Schwarz_L) /2)
        let error = istwert - SOLLWERT; //error soll null werden, damit pid 0° wird | linksbündig [-359, 359] [Schwarz, Weiß]

        let k_p: i32 = 9; // 0,03515625 (bei >> 8)
        let k_i: i32 = 367; //0,000349 (bei >> 20)
        let k_d: i32 = 18; //0,03515625 (bei >> 9)

        let p_term: i32 = (k_p * error) >> 8;
        
        self.error_vec.sum = self.error_vec.sum.saturating_add(error).clamp(-1000, 1000);
        let i_term: i32 = (k_i * self.error_vec.sum) >> 20;

        let d_term: i32 = (k_d * (error - self.error_vec.last_error)) >> 9;
        self.error_vec.last_error = error;

        let deg = p_term + i_term + d_term;

        let richtstärke_l: i32 = 37; //23 pro 10s | 8% schlechter
        let richtstärke_r: i32 = 34; //25 pro 10s | -8%, damit äqui

        let speed_l: i32 = richtstärke_l + deg;
        let speed_r: i32 = richtstärke_r - deg;

        self.motors.set_speed(speed_l, MotorSide::Left);
        self.motors.set_speed(speed_r, MotorSide::Right);
    }

<<<<<<< Updated upstream
    pub fn scan_nodes<M>(&mut self, p: Pipeline<M>) -> Pipeline<(MoveScanNode, M)>
    where
        M: NotIn<MoveScanNode>,{
        if p.state.movement_status != BotMovementStatus::ScanningNode{
            return Pipeline::resolve(p);
        }
        let zielstärke_l: i32 = 25; //23 pro 10s | 8% schlechter (realität)
        let zielstärke_r: i32 = 23; //25 pro 10s | -8%, damit äqui
=======
    pub fn get_orientation(&mut self) -> i32 {
        self.sensor.read_orientation()
    }

    pub fn scan_nodes<M>(&mut self, p: Pipeline<M>) -> Pipeline<(MoveScanNode, M)>
    where
        M: NotIn<MoveScanNode>,
        if p.state.movement_state != BotMovementStatus::ScanningNode{
            return Pipeline::resolve(p);
        }
        let mut zielstärke_l: i32 = 25; //23 pro 10s | 8% schlechter (realität)
        let mut zielstärke_r: i32 = 23; //25 pro 10s | -8%, damit äqui
>>>>>>> Stashed changes

        let node = self.sensor.read_rgb();
        let node_color: Color;
        if node.0 > node.1 && node.0 > node.2{
            node_color = Color::Red;
        } else if node.1 > node.0 && node.2 > node.0{
            node_color = Color::Blue;
        } else{
            node_color= Color::White;
        }
        //let versetung = versetzung des lichsensors (ich will genau drüber sein)
        //vorwärts um versetzung()
        let lumi: i32 = node.0 + node.1 + node.2;
        //Solange kein node da ist
        Pipeline::resolve(p)
    }
<<<<<<< Updated upstream
}

=======
>>>>>>> Stashed changes
