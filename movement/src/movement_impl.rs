use crate::config::*;
use crate::pid::Pid;
use bus::bus::Direction;
use bus::bus::{BotMovementStatus, BotPossiblePath, BusPriority, DIRECTIONS, DirectionArray};
use bus::cmp::*;
use bus::markers::{
    MoveCenterNode, MoveFollowLine, MovePathFollowStart, MoveScanNode, MoveSensors, MoveTurnAround,
};
use bus::pipeline_impl::Pipeline;
use robolab_bot_base::{RlMovement, movement::BotMovement};

#[allow(unused_imports)]
use tracing::{debug, error, info, trace, warn};

#[cfg(feature = "hardware")]
extern crate ev3dev_lang_rust;
#[cfg(feature = "hardware")]
use ev3dev_lang_rust::sound;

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

#[cfg(feature = "hardware")]
type BotMotors = Motors;
#[cfg(feature = "hardware")]
type BotSensors = Sensors;

#[cfg(not(feature = "hardware"))]
type BotMotors = MockMotors;
#[cfg(not(feature = "hardware"))]
type BotSensors = MockSensor;

#[derive(Default, Copy, Clone, PartialEq, Debug)]
enum TurnNodeState {
    #[default]
    Init,
    RotateGyro,
    FindBlack,
    FindWhite,
}

#[derive(RlMovement)]
pub struct Movement {
    pub motors: Box<dyn BotMotor>,
    pub sensor: Box<dyn BotSensor>,
    pub current_position: (i32, i32),
    pid: Pid,
    color: (Color, i32, (Color, i32)),
    motor_rotations: ((i32, i32), (i32, i32)),
    gyro: (i32, Direction),
    correct_pos: (bool, Duration, Option<Duration>),
    correct_ori: (bool, TurnNodeState),
    turn_offset: i32,
    reset: bool,
    sensor_tick: u32,
    obstacle_distance: i32,
    current_node: DirectionArray<bool>,
    last_node_color: Option<Color>,
    prev_node_color: Option<Color>,
    lerp_ticks: ((i32, i32), i32),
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
            pid: Pid::default(),
            color: (Color::default(), 0, (Color::Black, 0)),
            motor_rotations: ((0, 0), (0, 0)),
            gyro: (0, Direction::North),
            correct_pos: (false, Duration::from_secs(0), None),
            correct_ori: Default::default(),
            turn_offset: 0,
            reset: false,
            sensor_tick: 0,
            obstacle_distance: 2550,
            current_node: Default::default(),
            last_node_color: None,
            prev_node_color: None,
            lerp_ticks: Default::default(),
        }
    }

    pub fn setup(&mut self) {
        self.motors.setup();
        self.sensor.setup();

        self.correct_pos = (false, Duration::from_secs(0), None);
        self.correct_ori = Default::default();
        self.reset = false;

        #[cfg(feature = "hardware")]
        sound::set_volume(100).unwrap();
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

            for (r, g, b, c) in MEAN_COLORS {
                let dr = color.0 - r;
                let dg = color.1 - g;
                let db = color.2 - b;

                let dist_sq = dr.pow(2) + dg.pow(2) + db.pow(2);

                if dist_sq < leading_color.0 {
                    leading_color = (dist_sq, c);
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

            let error_color = (color.0 + color.1 + color.2) - TARGET_COLOR;

            (out_color, error_color, backtrace_color)
        };

        self.sensor_tick = self.sensor_tick.wrapping_add(1);

        if self.sensor_tick.is_multiple_of(30)
            || p.state.movement_status == BotMovementStatus::ScanningNode
            || p.state.movement_status == BotMovementStatus::TurnAround
            || p.state.movement_status == BotMovementStatus::PathFollowStart
        {
            self.gyro.0 = self.sensor.read_orientation();

            if p.state.movement_status == BotMovementStatus::PathFollow {
                self.motor_rotations = {
                    let current = self.motors.read_rotations();
                    let last = self.motor_rotations.1;
                    ((current.0 - last.0, current.1 - last.1), current)
                };
            };
        }

        if (self.sensor_tick.is_multiple_of(50) || self.obstacle_distance < 200)
            && p.state.movement_status == BotMovementStatus::PathFollow
        {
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

        let ori_now = (self.gyro.0 - self.gyro.1 as i32).rem_euclid(360) + 180;
        let ori_error = 180 - (-ori_now - p.state.upcomming_direction as i32).rem_euclid(360);
        // println!("{:?} -> {:?}: {}", self.gyro.1, p.state.upcomming_direction, ori_error);

        if self.correct_ori.1 == TurnNodeState::Init {
            self.correct_ori.1 = TurnNodeState::RotateGyro;
            if ori_error < 0 {
                self.correct_ori.0 = true;
            }
        }

        let dir = if !self.correct_ori.0 { 1 } else { -1 };

        if self.correct_ori.1 == TurnNodeState::RotateGyro {
            if ori_error.abs() > 30 {
                let (max_l, max_r) = Self::to_max(100, 100);
                self.motor_lerp(dir * max_l, -dir * max_r, 30);
                return Pipeline::resolve(p);
            }


            // self.motors.set_speed(dir * max_l, MotorSide::Left);
            // self.motors.set_speed(-dir * max_r, MotorSide::Right);
            self.lerp_ticks = Default::default();
            self.correct_ori.1 = TurnNodeState::FindBlack;
        }

        if self.correct_ori.1 == TurnNodeState::FindBlack {
            if self.color.0 == Color::Black {
                if self.correct_ori.0 {
                    self.correct_ori.1 = TurnNodeState::FindWhite;
                    return Pipeline::resolve(p);
                }
            } else {
                let (max_l, max_r) = Self::motor_corrected(20, 20);
                self.motor_lerp(dir * max_l, -dir * max_r, 10);
                return Pipeline::resolve(p);
            }
        }

        if self.correct_ori.1 == TurnNodeState::FindWhite
            && self.color.0 != Color::White
            && self.correct_ori.0
        {
            return Pipeline::resolve(p);
        }

        self.motors.set_speed(0, MotorSide::Both);

        self.sensor.calibrate_orientation();
        self.gyro = (0, p.state.upcomming_direction);
        p.state.last_node.1 = p.state.upcomming_direction;

        self.correct_pos = (false, Duration::from_secs(0), None);
        self.reset = false;
        self.pid.reset();
        self.lerp_ticks = Default::default();
        self.correct_ori = Default::default();
        self.motor_rotations.1 = self.motors.read_rotations();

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

        self.update_odometry();

        if self.obstacle_distance < 20 {
            println!("Obstacle found!");
            self.motors.set_speed(0, MotorSide::Both);
            p.state.movement_status = BotMovementStatus::TurnAround;
            return Pipeline::resolve(p);
        }

        if self.color.0 == Color::Red || self.color.0 == Color::Blue {
            self.motors.set_speed(0, MotorSide::Both);

            self.last_node_color = Some(self.color.0);
            self.apply_odometry(&mut p);

            p.state.movement_status = BotMovementStatus::PathFollowCenter;
        }

        Pipeline::resolve(p)
    }

    pub fn follow_line_action(&mut self) {
        let error = self.color.1;
        let dt_us = self.sensor.get_delta_t().as_micros().clamp(1, 20_000) as i32;

        let (speed_l, speed_r) = self.pid.follow_line(error, dt_us);

        self.motors.set_speed_unsafe(speed_l, speed_r);
    }

    pub fn center_node<M, I1, I2>(&mut self, mut p: Pipeline<M>) -> Pipeline<(MoveCenterNode, M)>
    where
        M: NotIn<MoveCenterNode> + Contains<MoveSensors, I1> + Contains<MoveSensors, I2>,
    {
        if p.state.movement_status != BotMovementStatus::PathFollowCenter {
            return Pipeline::resolve(p);
        }

        let (max_l, max_r) = Self::to_max(100, 100);
        let dt = self.sensor.get_delta_t();

        if self.correct_pos.2.is_none() {
            // self.motors.set_speed(max_l, MotorSide::Left);
            // self.motors.set_speed(max_r, MotorSide::Right);
            self.motor_lerp(max_l, max_r, 10);
            self.correct_pos.2 = Some(Duration::ZERO);
        }

        *self.correct_pos.2.as_mut().unwrap() += dt;

        if !self.correct_pos.0 {
            if self.color.0 != Color::Red && self.color.0 != Color::Blue {
                self.correct_pos.0 = true;
                self.correct_pos.1 = self.correct_pos.2.unwrap() * 5 / 2;
            }

            return Pipeline::resolve(p);
        }

        if self.correct_pos.2.unwrap() < self.correct_pos.1 {
            return Pipeline::resolve(p);
        }

        self.correct_pos = (false, Duration::from_secs(0), None);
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

        /*bestätigenden "swing" einbauen
        let on_node = self.node_swing(max_l, max_r);

        if !on_node{
            return Pipeline::resolve(p);
        }
        */
        /*  wieder zentrieren
         */

        self.motor_lerp(-max_l, max_r, 30);

        let ori_raw = self.gyro.0;
        if self.color.0 == Color::Black {
            let dir = Direction::match_orientation(ori_raw - self.gyro.1 as i32);
            self.current_node[dir] = true;
        }

        if ori_raw <= 360 {
            return Pipeline::resolve(p);
        }

        for dir in DIRECTIONS {
            if !self.current_node[dir] {
                p.state.current_node[dir] = BotPossiblePath::NoPath;
            }
        }

        if self.current_node.iter().all(|v| !v) {
            println!("Failed to scan Node!");
            self.reset = true;
            return Pipeline::resolve(p);
        }

        for dir in DIRECTIONS {
            p.intent
                .direction
                .set(dir, BusPriority::Low, self.current_node[dir]);
        }

        self.current_node = Default::default();

        println!(
            "North: {:?}; East: {:?}; South: {:?}; West: {:?};",
            p.intent.direction.get(Direction::North),
            p.intent.direction.get(Direction::East),
            p.intent.direction.get(Direction::South),
            p.intent.direction.get(Direction::West)
        );

        self.correct_pos = (false, Duration::from_secs(0), None);
        self.reset = false;

        //Self::finished_comm_sound();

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

        let ori = self.gyro.0;

        let (max_l, max_r) = Self::to_max(100, 100);

        if ori <= 90 || self.color.0 != Color::Black {
            self.motors.set_speed(-max_l, MotorSide::Left);
            self.motors.set_speed(max_r, MotorSide::Right);
        } else {
            self.motors.set_speed(0, MotorSide::Both);
            self.reset = false;
            p.state.obstacle_found = true;
            p.state.movement_status = BotMovementStatus::TurnAroundDone;
        };

        Pipeline::resolve(p)
    }

    fn motor_corrected(speed_l: i32, speed_r: i32) -> (i32, i32) {
        let out_l = speed_l;
        let out_r = BASE_SPEED_OFFSET * speed_r / BASE_SPEED;
        (out_l.clamp(-100, 100), out_r.clamp(-100, 100))
    }

    fn to_max(speed_l: i32, speed_r: i32) -> (i32, i32) {
        if speed_l == 0 && speed_r == 0 {
            return (0, 0);
        }

        let max_abs = speed_l.abs().max(speed_r.abs());
        let skalar = (100 << 15) / max_abs;

        let out_l = (BASE_SPEED * speed_l * skalar / 100) >> 15;
        let out_r = (BASE_SPEED_OFFSET * speed_r * skalar / 100) >> 15;

        (out_l.clamp(-100, 100), out_r.clamp(-100, 100))
    }

    fn motor_lerp(&mut self, speed_l: i32, speed_r: i32, ticks: i32) {
        if self.lerp_ticks.1 == 0 {
            let current_speed = self.motors.get_speed();
            if current_speed.0 == speed_l && current_speed.1 == speed_r {
                return;
            }
            self.lerp_ticks = (current_speed, ticks);
        }

        let remaining = self.lerp_ticks.1;
        let dspeed_l = (self.lerp_ticks.0.0 - speed_l) / remaining;
        let dspeed_r = (self.lerp_ticks.0.1 - speed_r) / remaining;

        let out_l = self.lerp_ticks.0.0 - dspeed_l;
        let out_r = self.lerp_ticks.0.1 - dspeed_r;

        self.lerp_ticks.0 = (out_l, out_r);
        self.lerp_ticks.1 -= 1;

        self.motors.set_speed(out_l, MotorSide::Left);
        self.motors.set_speed(out_r, MotorSide::Right);
    }

    fn get_sin(deg: i32) -> i16 {
        let index = deg.rem_euclid(360);
        SIN_LUT[index as usize]
    }

    fn get_cos(deg: i32) -> i16 {
        Self::get_sin(deg + 90)
    }

    fn get_coords_mm(&self) -> (i32, i32) {
        (self.current_position.0 >> 8, self.current_position.1 >> 8)
    }

    pub fn update_odometry(&mut self) {
        let d_rot = self.motor_rotations.0.0 + self.motor_rotations.0.1;
        let distance = d_rot * WHEEL_SCOPE / 28;

        let ori = self.gyro.0 - self.gyro.1 as i32;
        // println!("{}", ori.rem_euclid(360));
        let cos_v = Self::get_cos(ori) as i32;
        let sin_v = Self::get_sin(ori) as i32;

        self.current_position.0 += (distance * cos_v) >> 8;
        self.current_position.1 += (distance * sin_v) >> 8;
        // println!("{:?}", self.current_position);
    }

    fn apply_odometry<M>(&mut self, p: &mut Pipeline<M>) {
        let last_position = p.state.position;
        p.state.last_node.0 = last_position.0;
        p.state.position.1 = Direction::match_orientation(self.gyro.0 - self.gyro.1 as i32);

        let raw = self.get_coords_mm();

        // Snap a mm value to the nearest grid unit (500mm), corrected for parity.
        // same_color=true means even number of steps, false means odd.
        let parity_snap = |v: i32, same_color: bool| -> i32 {
            let units = (v.abs() + 250) / 500;
            let units = if (units % 2 == 0) == same_color {
                units
            } else {
                let alt_lo = units.saturating_sub(1);
                let alt_hi = units + 1;
                let d_lo = (alt_lo as i32 * 500 - v.abs()).abs();
                let d_hi = (alt_hi as i32 * 500 - v.abs()).abs();
                if d_lo <= d_hi { alt_lo } else { alt_hi }
            };
            units as i32 * v.signum()
        };

        let snapped = match (self.prev_node_color, self.last_node_color) {
            (Some(prev), Some(cur)) => {
                let same_color = prev == cur;
                (parity_snap(raw.0, same_color), parity_snap(raw.1, same_color))
            }
            _ => {
                // First node: no previous color, fall back to nearest 500mm
                let round_by_500 = |v: i32| -> i32 {
                    let mut o = v / 500;
                    if (v % 500).abs() >= 250 {
                        o += v.signum();
                    }
                    o
                };
                (round_by_500(raw.0), round_by_500(raw.1))
            }
        };

        p.state.position.0.0 += snapped.0;
        p.state.position.0.1 += snapped.1;
        println!("Pos: {:?} {:?}", p.state.position.0, (raw.0 - (snapped.0 * 500), raw.1 - (snapped.1 * 500)));

        self.current_position = (0, 0);
    }

    fn finished_comm_sound() {
        // #[cfg(feature = "hardware")]
        // sound::tone_sequence(&[
        //     (392.00, 350, 100),
        //     (392.00, 350, 100),
        //     (392.00, 350, 100),
        //     (311.1, 250, 100),
        //     (466.20, 025, 100),
        //     (392.00, 350, 100),
        //     (311.10, 250, 100),
        //     (466.2, 025, 100),
        //     (392.00, 700, 100),
        //     (587.32, 350, 100),
        //     (587.32, 350, 100),
        //     (587.32, 350, 100),
        //     (622.26, 250, 100),
        //     (466.20, 025, 100),
        //     (369.99, 350, 100),
        //     (311.10, 250, 100),
        //     (466.20, 025, 100),
        //     (392.00, 700, 100),
        //     (784.00, 350, 100),
        //     (392.00, 250, 100),
        //     (392.00, 025, 100),
        //     (784.00, 350, 100),
        //     (739.98, 250, 100),
        //     (698.46, 025, 100),
        //     (659.26, 025, 100),
        //     (622.26, 025, 100),
        //     (659.26, 050, 400),
        //     (415.30, 025, 200),
        //     (554.36, 350, 100),
        //     (523.25, 250, 100),
        //     (493.88, 025, 100),
        //     (466.16, 025, 100),
        //     (440.00, 025, 100),
        //     (466.16, 050, 400),
        //     (311.13, 025, 200),
        //     (369.99, 350, 100),
        //     (311.13, 250, 100),
        //     (392.00, 025, 100),
        //     (466.16, 350, 100),
        //     (392.00, 250, 100),
        //     (466.16, 025, 100),
        //     (587.32, 700, 100),
        //     (784.00, 350, 100),
        //     (392.00, 250, 100),
        //     (392.00, 025, 100),
        //     (784.00, 350, 100),
        //     (739.98, 250, 100),
        //     (698.46, 025, 100),
        //     (659.26, 025, 100),
        //     (622.26, 025, 100),
        //     (659.26, 050, 400),
        //     (415.30, 025, 200),
        //     (554.36, 350, 100),
        //     (523.25, 250, 100),
        //     (493.88, 025, 100),
        //     (466.16, 025, 100),
        //     (440.00, 025, 100),
        //     (466.16, 050, 400),
        //     (311.13, 025, 200),
        //     (392.00, 350, 100),
        //     (311.13, 250, 100),
        //     (466.16, 025, 100),
        //     (392.00, 300, 150),
        //     (311.13, 250, 100),
        //     (466.16, 025, 100),
        //     (392.00, 700, 0),
        // ]).unwrap();
    }

    /*
    fn node_swing(&mut self, max_l: i32, max_r: i32) -> bool {
        let mut on_node: bool = false;
        let grenze = 5;
        //self.reset == true an dieser stelle

        if self.gyro.0 >= -grenze && self.gyro.0 < 0 && self.reset {
            self.motors.set_speed(max_l, MotorSide::Left);
            self.motors.set_speed(-max_r, MotorSide::Right);
            if self.gyro.0 == -grenze {
                if self.color.0 == Color::Red || self.color.0 == Color::Blue {
                    on_node = true;
                }
                self.reset == false;
            }
        }
        if self.gyro.0 >= -grenze && self.gyro.0 < grenze && !self.reset {
            self.motors.set_speed(-max_l, MotorSide::Left);
            self.motors.set_speed(max_r, MotorSide::Right);
            if self.gyro.0 == grenze {
                if self.color.0 == Color::Red || self.color.0 == Color::Blue {
                    on_node = true;
                }
                self.reset = true;
            }
        }
        on_node
    }
    */
}
