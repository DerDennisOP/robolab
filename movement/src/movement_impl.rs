use bus::bus::{BotMovementStatus, BotPossiblePath, BusPriority};
use bus::cmp::*;
use bus::markers::{
    MoveCenterNode, MoveFollowLine, MovePathFollowStart, MoveScanNode, MoveSensors, MoveTurnAround,
    MoveUpdateOdemetry,
};
use bus::pipeline_impl::Pipeline;
use robolab_bot_base::{RlMovement, movement::BotMovement, planet::Direction};

#[allow(unused_imports)]
use tracing::{debug, error, info, trace, warn};

#[cfg(feature = "hardware")]
extern crate ev3dev_lang_rust;

#[allow(unused_imports)]
use crate::motor::{BotMotor, MockMotors, MotorSide};

#[cfg(feature = "hardware")]
use crate::motor::Motors;

#[allow(unused_imports)]
use crate::sensors::{BotSensor, Color, MockSensor};

#[cfg(feature = "hardware")]
use crate::sensors::Sensors;

use std::{thread, time::Duration};

use std::fs::File;
use std::io::Write;

use std::io;

const WHEEL_RADIUS: i32 = 14;
const BASE_SPEED: i32 = 50;
const BASE_SPEED_OFFSET: i32 = (BASE_SPEED as f32 * 0.92).round() as i32;
const SIN_LUT: [i16; 360] = [
    0, 4, 9, 13, 18, 22, 27, 31, 35, 40, 44, 49, 53, 57, 62, 66, 70, 75, 79, 83, 87, 91, 96, 100,
    104, 108, 112, 116, 120, 124, 128, 131, 135, 139, 143, 146, 150, 153, 157, 160, 164, 167, 171,
    174, 177, 180, 183, 186, 190, 192, 195, 198, 201, 204, 206, 209, 211, 214, 216, 219, 221, 223,
    225, 227, 229, 231, 233, 235, 236, 238, 240, 241, 243, 244, 245, 246, 247, 248, 249, 250, 251,
    252, 253, 253, 254, 254, 254, 255, 255, 255, 255, 255, 255, 255, 254, 254, 254, 253, 253, 252,
    251, 250, 249, 248, 247, 246, 245, 244, 243, 241, 240, 238, 236, 235, 233, 231, 229, 227, 225,
    223, 221, 219, 216, 214, 211, 209, 206, 204, 201, 198, 195, 192, 190, 186, 183, 180, 177, 174,
    171, 167, 164, 160, 157, 153, 150, 146, 143, 139, 135, 131, 128, 124, 120, 116, 112, 108, 104,
    100, 96, 91, 87, 83, 79, 75, 70, 66, 62, 57, 53, 49, 44, 40, 35, 31, 27, 22, 18, 13, 9, 4, 0,
    -4, -9, -13, -18, -22, -27, -31, -35, -40, -44, -49, -53, -57, -62, -66, -70, -75, -79, -83,
    -87, -91, -96, -100, -104, -108, -112, -116, -120, -124, -128, -131, -135, -139, -143, -146,
    -150, -153, -157, -160, -164, -167, -171, -174, -177, -180, -183, -186, -190, -192, -195, -198,
    -201, -204, -206, -209, -211, -214, -216, -219, -221, -223, -225, -227, -229, -231, -233, -235,
    -236, -238, -240, -241, -243, -244, -245, -246, -247, -248, -249, -250, -251, -252, -253, -253,
    -254, -254, -254, -255, -255, -255, -255, -255, -255, -255, -254, -254, -254, -253, -253, -252,
    -251, -250, -249, -248, -247, -246, -245, -244, -243, -241, -240, -238, -236, -235, -233, -231,
    -229, -227, -225, -223, -221, -219, -216, -214, -211, -209, -206, -204, -201, -198, -195, -192,
    -190, -186, -183, -180, -177, -174, -171, -167, -164, -160, -157, -153, -150, -146, -143, -139,
    -135, -131, -128, -124, -120, -116, -112, -108, -104, -100, -96, -91, -87, -83, -79, -75, -70,
    -66, -62, -57, -53, -49, -44, -40, -35, -31, -27, -22, -18, -13, -9, -4,
];

#[cfg(feature = "hardware")]
type BotMotors = Motors;
#[cfg(feature = "hardware")]
type BotSensors = Sensors;

#[cfg(not(feature = "hardware"))]
type BotMotors = MockMotors;
#[cfg(not(feature = "hardware"))]
type BotSensors = MockSensor;

#[derive(Debug, Clone, Default)]
struct ErrorVec {
    last_error: i32,
    sum: i32,
}

type ColorCentroids = [(i32, i32, i32, Color); 4];

#[derive(RlMovement)]
pub struct Movement {
    pub motors: Box<dyn BotMotor>,
    pub sensor: Box<dyn BotSensor>,
    pub current_position: (i32, i32),
    error_vec: ErrorVec,
    color_centroids: ColorCentroids,
    color: (Color, i32, (Color, i32)),
    motor_rotations: ((i32, i32), (i32, i32)),
    motor_correction: i32,
    gyro: (i32, Direction),
    correct_pos: (bool, i32),
    correct_ori: bool,
    turn_offset: i32,
    reset: bool,
    sensor_tick: u32,
    obstacle_distance: i32,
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
        self.follow_line_action();
        None
    }
}

impl Movement {
    pub fn new() -> Self {
        let motors = Box::new(BotMotors::new());
        let sensor = Box::new(BotSensors::new());

        Self {
            motors,
            sensor,
            current_position: (0, 0),
            error_vec: ErrorVec::default(),
            color_centroids: ColorCentroids::default(),
            motor_correction: 0,
            color: (Color::default(), 0, (Color::Black, 0)),
            motor_rotations: ((0, 0), (0, 0)),
            gyro: (0, Direction::North),
            correct_pos: (false, 0),
            correct_ori: false,
            turn_offset: 0,
            reset: false,
            sensor_tick: 0,
            obstacle_distance: i32::MAX,
        }
    }

    pub fn setup(&mut self) {
        self.motors.setup();
        self.sensor.setup();

        self.motor_correction = 327; // 0.08 << 12
        self.color_centroids = [
            (24, 49, 12, Color::Black),
            (223, 335, 173, Color::White),
            (156, 50, 19, Color::Red),
            (32, 123, 76, Color::Blue),
        ];
        self.correct_pos = (false, 0);
        self.correct_ori = false;
        self.reset = false;
    }

    pub fn write(&mut self) {
        println!("Which color caribrate? [red, blue, black, white]: ");
        let mut farbe = String::new();
        io::stdin()
            .read_line(&mut farbe)
            .expect("Couldn't read user input!");
        let path = format!("{}.csv", farbe.trim());
        let mut file = File::create(path).unwrap();

        file.write_all("r,g,b".as_bytes()).unwrap();

        for _ in 1..=100 {
            let rgb: (i32, i32, i32) = self.sensor.read_rgb();
            let rgb_str = format!("{},{},{}\n", rgb.0, rgb.1, rgb.2);
            file.write_all(rgb_str.as_bytes()).unwrap();

            thread::sleep(Duration::from_millis(200));
        }
    }

    pub fn read_sensors<M>(&mut self, p: Pipeline<M>) -> Pipeline<(MoveSensors, M)>
    where
        M: NotIn<MoveSensors>,
    {
        self.color = {
            let color = self.sensor.read_rgb();
            const COLOR_MIN_DIST: i32 = 1000;
            let mut leading_color = (COLOR_MIN_DIST, Color::White);
            let mut target_color = (0, 0, 0);

            for (r, g, b, c) in self.color_centroids {
                let dr = color.0 - r;
                let dg = color.1 - g;
                let db = color.2 - b;

                let dist_sq = dr.pow(2) + dg.pow(2) + db.pow(2);

                if dist_sq < leading_color.0 {
                    leading_color = (dist_sq, c);
                }

                if c == Color::Black || c == Color::White {
                    target_color.0 += r >> 1;
                    target_color.1 += g >> 1;
                    target_color.2 += b >> 1;
                }
            }

            let backtrace_color = if leading_color.1 == self.color.2.0 {
                (self.color.2.0, self.color.2.1 + 1)
            } else {
                (leading_color.1, 0)
            };

            let out_color = if self.color.2.1 >= 5 {
                leading_color.1
            } else {
                self.color.0
            };

            let error_color =
                (color.0 + color.1 + color.2) - (target_color.0 + target_color.1 + target_color.2);

            (out_color, error_color, backtrace_color)
        };

        self.motor_rotations = {
            let current = self.motors.read_rotations();
            let last = self.motor_rotations.1;
            ((current.0 - last.0, current.1 - last.1), current)
        };

        self.sensor_tick = self.sensor_tick.wrapping_add(1);

        if self.sensor_tick.is_multiple_of(5)
            || p.state.movement_status == BotMovementStatus::ScanningNode
            || p.state.movement_status == BotMovementStatus::TurnAround
            || p.state.movement_status == BotMovementStatus::PathFollowStart
        {
            self.gyro.0 = self.sensor.read_orientation();
        }

        if self.sensor_tick.is_multiple_of(10) {
            self.obstacle_distance = self.sensor.read_distance();
        }

        Pipeline::resolve(p)
    }

    pub fn path_follow_start<M, I>(
        &mut self,
        mut p: Pipeline<M>,
    ) -> Pipeline<(MovePathFollowStart, M)>
    where
        M: NotIn<MovePathFollowStart> + Contains<MoveSensors, I>,
    {
        if p.state.movement_status != BotMovementStatus::PathFollowStart {
            return Pipeline::resolve(p);
        }

        let ori_raw = self.gyro.0;
        let ori_enum = Self::match_orientation(ori_raw - 45);
        let (max_l, max_r) = Self::to_max(100, 100);
        let ori_into_node = self.gyro.1;
        let mut bound: (i32, i32);
        if ori_enum != p.state.upcomming_direction {
            match ori_into_node {
                Direction::North => {
                    bound = match p.state.upcomming_direction {
                        Direction::North => (160, 180),
                        Direction::West => (250, 270),
                        Direction::South => (340, 360),
                        Direction::East => (70, 90),
                    };
                },
                Direction::West => {
                    bound = match p.state.upcomming_direction {
                        Direction::North => (70, 90),
                        Direction::West => (160, 180),
                        Direction::South => (250, 270),
                        Direction::East => (340, 360),
                    };
                },
                Direction::South => {
                    bound = match p.state.upcomming_direction {
                        Direction::North => (340, 360),
                        Direction::West => (70, 90),
                        Direction::South => (160, 180),
                        Direction::East => (250, 270),
                    };
                },
                Direction::East => {
                    //potenziell switchen mit west, weil sensor verkehrt ist, aber idk. muss getestet werden
                    bound = match p.state.upcomming_direction {
                        Direction::North => (250, 270),
                        Direction::West => (340, 360),
                        Direction::South => (70, 90),
                        Direction::East => (180, 160),
                    };
                },
            };

            if !(ori_raw > bound.0 && ori_raw <= bound.1 && self.color.0 == Color::Black) {
                self.motors.set_speed(-max_l, MotorSide::Left);
                self.motors.set_speed(max_r, MotorSide::Right);
            };
        };

        if ori_enum == p.state.upcomming_direction {
            return Pipeline::resolve(p);
        };

        self.correct_pos = (false, 0);
        self.reset = false;
        self.error_vec = ErrorVec::default();

        self.motors.set_speed(0, MotorSide::Both);

        p.state.movement_status = BotMovementStatus::PathFollow;

        Pipeline::resolve(p)
    }

    pub fn follow_line<M, I1, I2>(&mut self, mut p: Pipeline<M>) -> Pipeline<(MoveFollowLine, M)>
    where
        M: NotIn<MoveFollowLine> + Contains<MoveSensors, I1> + Contains<MovePathFollowStart, I2>,
    {
        if p.state.movement_status != BotMovementStatus::PathFollow {
            return Pipeline::resolve(p);
        }

        self.follow_line_action();

        if self.obstacle_distance < 200 && !p.state.obstacle_found {
            self.motors.set_speed(0, MotorSide::Both);
            p.state.movement_status = BotMovementStatus::TurnAround;
            return Pipeline::resolve(p);
        }

        if self.color.0 == Color::Red || self.color.0 == Color::Blue {
            self.motors.set_speed(0, MotorSide::Both);

            p.state.position.1 = Self::match_orientation(self.gyro.0);

            p.state.movement_status = BotMovementStatus::PathFollowCenter;
        }

        Pipeline::resolve(p)
    }

    fn match_orientation(orientation: i32) -> Direction {
        // let ori = (orientation - self.gyro.1 as i32) % 360;
        // let ori = if ori < 0 { 360 + ori } else { ori };
        let ori = orientation.rem_euclid(360);

        match ori {
            _ if ori > 315 || ori <= 45 => Ok(Direction::North),
            _ if ori > 45 && ori <= 135 => Ok(Direction::West),
            _ if ori > 135 && ori <= 225 => Ok(Direction::South),
            _ if ori > 225 && ori <= 315 => Ok(Direction::East),
            _ => Err("Broken Values from Gyro"),
        }
        .map_err(|e| eprintln!("{}", e))
        .unwrap()
    }

    pub fn follow_line_action(&mut self) {
        let error = self.color.1;

        const K_P: i32 = 18; // 0,03515625 >> 8
        const K_I: i32 = 367; // 0,000349 >> 20
        const K_D: i32 = 18; // 0,03515625 >> 9
        const THROTTLE: i32 = 50;
        const SENSITIVITY: i32 = 2;
        const DT_NOM_US: i32 = 10_000;

        let dt_us = self.sensor.get_delta_t().as_micros().clamp(1, 100_000) as i32;

        let p_term: i32 = (K_P * error) >> 8;

        self.error_vec.sum = self
            .error_vec
            .sum
            .saturating_add(error * dt_us / DT_NOM_US)
            .clamp(-10_000, 10_000);

        let i_term: i32 = (K_I * self.error_vec.sum) >> 20;

        let d_term: i32 = (K_D * (error - self.error_vec.last_error) * DT_NOM_US) / (dt_us * 512);
        self.error_vec.last_error = error;

        let mut deg = p_term + i_term + d_term;
        deg = (SENSITIVITY * deg).clamp(-90, 90);

        let speed_l = (THROTTLE + deg).clamp(-100, 100);
        let speed_r = (THROTTLE - deg).clamp(-100, 100);

        let (max_l, max_r) = Movement::to_max(speed_l, speed_r);

        self.motors.set_speed(max_l, MotorSide::Left);
        self.motors.set_speed(max_r, MotorSide::Right);
    }

    pub fn center_node<M, I1, I2>(&mut self, mut p: Pipeline<M>) -> Pipeline<(MoveCenterNode, M)>
    where
        M: NotIn<MoveCenterNode> + Contains<MoveSensors, I1> + Contains<MoveSensors, I2>,
    {
        if p.state.movement_status != BotMovementStatus::PathFollowCenter {
            return Pipeline::resolve(p);
        }

        let (max_l, max_r) = Self::to_max(100, 100);

        if !self.correct_pos.0 {
            self.motors.set_speed(max_l, MotorSide::Left);
            self.motors.set_speed(max_r, MotorSide::Right);
            if self.color.0 != Color::Red && self.color.0 != Color::Blue {
                self.correct_pos = (true, 25);
            }

            return Pipeline::resolve(p);
        }

        if self.correct_pos.1 > 0 {
            self.motors.set_speed(max_l, MotorSide::Left);
            self.motors.set_speed(max_r, MotorSide::Right);
            self.correct_pos.1 -= 1;
            return Pipeline::resolve(p);
        }

        self.correct_pos = (false, 0);
        self.motors.set_speed(0, MotorSide::Both);
        p.state.movement_status = BotMovementStatus::PathFollowDone;

        Pipeline::resolve(p)
    }

    pub fn scan_nodes<M, I>(&mut self, mut p: Pipeline<M>) -> Pipeline<(MoveScanNode, M)>
    where
        M: NotIn<MoveScanNode> + Contains<MoveSensors, I>,
    {
        if p.state.movement_status != BotMovementStatus::ScanningNode
            || p.state.communication_status.receive_message
        {
            return Pipeline::resolve(p);
        }

        let (max_l, max_r) = Self::to_max(100, 100);

        if !self.reset {
            self.sensor.calibrate_orientation();
            self.gyro = (0, p.state.position.1);
            self.reset = true;
        };

        self.motors.set_speed(-max_l, MotorSide::Left);
        self.motors.set_speed(max_r, MotorSide::Right);

        let ori_raw = self.gyro.0;
        if self.color.0 == Color::Black {
            match Self::match_orientation(ori_raw) {
                Direction::North => p.state.current_node.0 = BotPossiblePath::Unexplored,
                Direction::East => p.state.current_node.1 = BotPossiblePath::Unexplored,
                Direction::South => p.state.current_node.2 = BotPossiblePath::Unexplored,
                Direction::West => p.state.current_node.3 = BotPossiblePath::Unexplored,
            }
        }

        if ori_raw <= 360 {
            return Pipeline::resolve(p);
        }

        p.intent.direction.north.set(
            BusPriority::Low,
            p.state.current_node.0 == BotPossiblePath::Unexplored,
        );
        p.intent.direction.east.set(
            BusPriority::Low,
            p.state.current_node.1 == BotPossiblePath::Unexplored,
        );
        p.intent.direction.south.set(
            BusPriority::Low,
            p.state.current_node.2 == BotPossiblePath::Unexplored,
        );
        p.intent.direction.west.set(
            BusPriority::Low,
            p.state.current_node.3 == BotPossiblePath::Unexplored,
        );

        println!(
            "North: {:?}; East: {:?}; South: {:?}; West: {:?};",
            p.intent.direction.north.get(),
            p.intent.direction.east.get(),
            p.intent.direction.south.get(),
            p.intent.direction.west.get()
        );

        self.correct_pos = (false, 0);
        self.reset = false;

        self.motors.set_speed(0, MotorSide::Both);
        p.state.movement_status = BotMovementStatus::ScanningNodeDone;
        Pipeline::resolve(p)
    }

    pub fn turn_around<M, I1, I2>(&mut self, mut p: Pipeline<M>) -> Pipeline<(MoveTurnAround, M)>
    where
        M: NotIn<MoveTurnAround> + Contains<MoveSensors, I1> + Contains<MoveFollowLine, I2>,
    {
        if p.state.movement_status != BotMovementStatus::TurnAround {
            return Pipeline::resolve(p);
        }

        if !self.reset {
            self.turn_offset = self.gyro.0;
            self.reset = true;
        };

        let ori = self.gyro.0 - self.turn_offset;
        let (max_l, max_r) = Self::to_max(100, 100);

        self.motors.set_speed(-max_l, MotorSide::Left);
        self.motors.set_speed(max_r, MotorSide::Right);

        if ori <= 90 || self.color.0 != Color::Black {
            return Pipeline::resolve(p);
        };

        self.motors.set_speed(0, MotorSide::Both);

        self.reset = false;
        p.state.obstacle_found = true;
        p.state.movement_status = BotMovementStatus::TurnAroundDone;

        Pipeline::resolve(p)
    }

    fn to_max(speed_l: i32, speed_r: i32) -> (i32, i32) {
        if speed_l == 0 && speed_r == 0 {
            return (0, 0);
        }

        let max_abs = speed_l.abs().max(speed_r.abs());
        let skalar = (100 << 15) / max_abs;

        let out_l = (BASE_SPEED * speed_l * skalar / 100) >> 15;
        let out_r = (BASE_SPEED_OFFSET * speed_r * skalar / 100) >> 15;

        (out_l, out_r)
    }

    fn get_sin(deg: i32) -> i16 {
        let index = deg.rem_euclid(360);
        SIN_LUT[index as usize]
    }

    fn get_cos(deg: i32) -> i16 {
        Self::get_sin(deg + 90)
    }

    fn get_coords_mm(&self) -> (i32, i32) {
        (
            (self.current_position.0 >> 8),
            (self.current_position.1 >> 8),
        )
    }

    pub fn update_odometry<M, I1, I2, I3, I4>(
        &mut self,
        mut p: Pipeline<M>,
    ) -> Pipeline<(MoveUpdateOdemetry, M)>
    where
        M: NotIn<MoveUpdateOdemetry>
            + Contains<MoveSensors, I1>
            + Contains<MoveFollowLine, I2>
            + Contains<MoveTurnAround, I3>
            + Contains<MoveScanNode, I4>,
    {
        if p.state.movement_status != BotMovementStatus::PathFollow
            && p.state.movement_status != BotMovementStatus::PathFollowDone
        {
            return Pipeline::resolve(p);
        };

        let d_rot = self.motor_rotations.0.0 + self.motor_rotations.0.1;
        let distance = d_rot * WHEEL_RADIUS / 2;

        let cos_v = Self::get_cos(self.gyro.0) as i32;
        let sin_v = Self::get_sin(self.gyro.0) as i32;

        self.current_position.0 += (distance * cos_v) >> 8;
        self.current_position.1 += (distance * sin_v) >> 8;

        if p.state.movement_status == BotMovementStatus::PathFollowDone {
            let last_position = p.state.position;
            p.state.last_node = last_position;

            let round_by_500 = |v: i32| -> i32 {
                let mut o = v / 500;
                if (v % 500).abs() >= 250 {
                    if v > 0 {
                        o += 1;
                    } else {
                        o -= 1;
                    }
                }

                o
            };

            let mut current_position = self.get_coords_mm();
            current_position = (
                round_by_500(current_position.0),
                round_by_500(current_position.1),
            );

            p.state.position.0.0 += current_position.0;
            p.state.position.0.1 += current_position.1;
            p.state.position.1 =
                Self::match_orientation(self.gyro.0.rem_euclid(360 - self.gyro.1 as i32));

            self.current_position = (0, 0);
        }

        Pipeline::resolve(p)
    }
}
