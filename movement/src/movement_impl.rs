use crate::config::*;
use crate::pid::Pid;
use bus::bus::Direction;
use bus::bus::{
    BotMovementStatus, BotPossiblePath, BusPriority, DIRECTIONS, DirectionArray, SoundType,
};
use bus::cmp::*;
use bus::markers::{
    CommReceiveMessage, MoveCenterNode, MoveFollowLine, MovePathFollowStart, MoveScanNode,
    MoveSensors, MoveTurnAround, PlaySound,
};
use bus::pipeline_impl::Pipeline;
use robolab_bot_base::{RlMovement, movement::BotMovement};

#[allow(unused_imports)]
use tracing::{debug, error, info, trace, warn};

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
extern crate ev3dev_lang_rust;
#[cfg(feature = "hardware")]
use ev3dev_lang_rust::sound;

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
    motor_rotations: ((i32, i32), (i32, i32), (i32, i32)),
    gyro: (i32, Direction),
    gyro_init: bool,
    correct_pos: (bool, Duration, bool),
    correct_ori: (bool, TurnNodeState),
    turn_offset: i32,
    reset: bool,
    sensor_tick: u32,
    obstacle_distance: i32,
    current_node: DirectionArray<bool>,
    last_node_color: Option<Color>,
    prev_node_color: Option<Color>,
    lerp_ticks: ((i32, i32), i32),
    count: i32,
    throttle: (i32, i32, i32, i32),
    mean_colors: (ColorCentroids, i32),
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
            motor_rotations: ((0, 0), (0, 0), (0, 0)),
            gyro: (0, Direction::North),
            gyro_init: false,
            correct_pos: Default::default(),
            correct_ori: Default::default(),
            turn_offset: 0,
            reset: false,
            sensor_tick: 0,
            obstacle_distance: 2550,
            current_node: Default::default(),
            last_node_color: None,
            prev_node_color: None,
            lerp_ticks: Default::default(),
            count: 0,
            throttle: Default::default(),
            mean_colors: Default::default(),
        }
    }

    pub fn setup(&mut self) {
        self.motors.setup();
        self.sensor.setup();
        self.mean_colors = self.sensor.calibrate_rgb();

        self.init_sensors();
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

    fn init_sensors(&mut self) {
        self.gyro.0 = self.sensor.read_orientation();

        self.motor_rotations = {
            let current = self.motors.read_rotations();
            (
                (
                    current.0 - self.motor_rotations.2.0,
                    current.1 - self.motor_rotations.2.1,
                ),
                current,
                self.motor_rotations.2,
            )
        };

        self.read_battery();
    }

    fn read_battery(&mut self) {
        let battery = self.sensor.read_battery();
        let m_bat = ((battery - BAT_FULL) * 100) / (BAT_FULL - BAT_LOW);

        self.throttle.0 = (m_bat * THROTTLE_FULL + (100 - m_bat) * THROTTLE_LOW) / 100;
        self.throttle.1 = (m_bat * BASE_SPEED_FULL + (100 - m_bat) * BASE_SPEED_LOW) / 100;
        self.throttle.2 =
            (m_bat * BASE_SPEED_OFFSET_FULL + (100 - m_bat) * BASE_SPEED_OFFSET_LOW) / 100;
        self.throttle.3 = (m_bat * CURVE_FACTOR_FULL + (100 - m_bat) * CURVE_FACTOR_LOW) / 100;
        //println!("{:?}", self.throttle);
    }

    pub fn read_sensors<M>(&mut self, p: Pipeline<M>) -> Pipeline<(MoveSensors, M)>
    where
        M: NotIn<MoveSensors>,
    {
        self.color = {
            let color = self.sensor.read_rgb();
            const COLOR_MIN_DIST: i32 = 1000;
            let mut leading_color = (COLOR_MIN_DIST, Color::White);
            // println!("{:?}", color);

            for (r, g, b, c) in self.mean_colors.0 {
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

            let out_color = if self.color.2.1 >= 2 {
                leading_color.1
            } else {
                self.color.0
            };

            let error_color = (color.0 + color.1 + color.2) - self.mean_colors.1;

            (out_color, error_color, backtrace_color)
        };

        self.sensor_tick = self.sensor_tick.wrapping_add(1);

        if self.sensor_tick.is_multiple_of(10)
            || p.state.movement_status == BotMovementStatus::ScanningNode
            || p.state.movement_status == BotMovementStatus::TurnAround
            || p.state.movement_status == BotMovementStatus::PathFollowStart
        {
            self.gyro.0 = self.sensor.read_orientation();

            if p.state.movement_status == BotMovementStatus::PathFollow {
                self.motor_rotations = {
                    let current = self.motors.read_rotations();
                    (
                        (
                            current.0 - self.motor_rotations.2.0,
                            current.1 - self.motor_rotations.2.1,
                        ),
                        current,
                        self.motor_rotations.2,
                    )
                };

                self.update_odometry();
            };
        }

        if (self.sensor_tick.is_multiple_of(50) || self.obstacle_distance < 300)
            && (p.state.movement_status == BotMovementStatus::PathFollow || p.state.movement_status == BotMovementStatus::PathFollowStart)
        {
            self.obstacle_distance = self.sensor.read_distance();
        }

        if self.sensor_tick.is_multiple_of(1000) {
            self.read_battery();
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

        if !p.state.obstacle_found {
            self.gyro.1 = p.state.position.1;

            let ori_now = (self.gyro.0 - self.gyro.1 as i32).rem_euclid(360) + 180;
            let ori_error = 180 - (-ori_now - p.state.upcomming_direction as i32).rem_euclid(360);
            // println!(
            //     "{} {} {:?} -> {:?}: {}",
            //     ori_now.rem_euclid(360), ori_error, self.gyro, p.state.upcomming_direction, ori_error
            // );

            if self.correct_ori.1 == TurnNodeState::Init {
                self.correct_ori.1 = TurnNodeState::RotateGyro;
                if ori_error < 0 {
                    self.correct_ori.0 = true;
                }
            }

            let dir = if !self.correct_ori.0 { 1 } else { -1 };

            if self.correct_ori.1 == TurnNodeState::RotateGyro {
                if ori_error.abs() > 30 {
                    let (max_l, max_r) = self.to_max(100, 100);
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
                    let (max_l, max_r) = self.motor_corrected(20, 20);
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

            if self.obstacle_distance < 400 {
                println!("obstacle found!");
                p.state.obstacle_found = true;
                p.state.play_sound = SoundType::Turn;

                let (max_l, max_r) = self.to_max(100, 100);
                self.motors.set_speed(-max_l, MotorSide::Left);
                self.motors.set_speed(max_r, MotorSide::Right);
            } else {
                self.reset = false;
                self.pid.reset();
                self.lerp_ticks = Default::default();
                self.correct_ori = Default::default();
                let rot = self.motors.read_rotations();
                self.motor_rotations = ((0, 0), rot, rot);
                p.state.movement_status = BotMovementStatus::PathFollow;
                return Pipeline::resolve(p);
            }
        }

        if self.gyro.0 < 180 {
            return Pipeline::resolve(p);
        }

        if !self.reset {
            self.motors.set_speed(0, MotorSide::Both);
            self.reset = true;
            self.pid.reset();
            self.lerp_ticks = Default::default();
            self.correct_ori = Default::default();

            let rot = self.motors.read_rotations();
            self.motor_rotations = ((0, 0), rot, rot);
            self.apply_odometry(&mut p);

            self.sensor.calibrate_orientation();
            self.gyro = (0, p.state.position.1);

            let (max_l, max_r) = self.to_max(100, 100);
            self.motors.set_speed(-max_l, MotorSide::Left);
            self.motors.set_speed(max_r, MotorSide::Right);
        }

        if self.gyro.0 < 10 {
            return Pipeline::resolve(p);
        }

        self.motors.set_speed(0, MotorSide::Both);
        self.reset = false;
        p.state.movement_status = BotMovementStatus::PathFollowDone;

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

        if self.obstacle_distance < 50 {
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

        let (speed_l, speed_r) = self.pid.follow_line(error, dt_us, self.throttle);

        self.motors.set_speed_unsafe(speed_l, speed_r);
    }

    pub fn center_node<M, I1, I2>(&mut self, mut p: Pipeline<M>) -> Pipeline<(MoveCenterNode, M)>
    where
        M: NotIn<MoveCenterNode> + Contains<MoveSensors, I1> + Contains<MoveSensors, I2>,
    {
        if p.state.movement_status != BotMovementStatus::PathFollowCenter {
            return Pipeline::resolve(p);
        }

        if !self.correct_pos.2 {
            let dt = self.sensor.get_delta_t();

            if !self.correct_pos.0 {
                let (max_l, max_r) = self.to_max(100, 100);
                self.motors.set_speed(max_l, MotorSide::Left);
                self.motors.set_speed(max_r, MotorSide::Right);
                self.correct_pos.1 = Duration::ZERO;
                self.correct_pos.0 = true;
            }

            self.correct_pos.1 += dt;

            #[cfg(feature = "hardware")]
            const T_CENTER: Duration = Duration::from_millis(800);

            #[cfg(not(feature = "hardware"))]
            const T_CENTER: Duration = Duration::from_millis(1700);

            if self.correct_pos.1 < T_CENTER {
                return Pipeline::resolve(p);
            }

            self.motors.set_speed(0, MotorSide::Both);

            self.sensor.calibrate_orientation();
            self.gyro = (0, p.state.position.1);

            let (max_l, max_r) = self.to_max(100, 100);
            self.motors.set_speed(-max_l, MotorSide::Left);
            self.motors.set_speed(max_r, MotorSide::Right);

            self.correct_pos.2 = true;
            return Pipeline::resolve(p);
        } else if self.gyro.0 < 8 {
            return Pipeline::resolve(p);
        }

        self.motors.set_speed(0, MotorSide::Both);
        self.correct_pos = Default::default();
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

        if !self.gyro_init {
            self.gyro.1 = p.state.init.start.1;
            self.gyro_init = true;
        }

        let (max_l, max_r) = self.to_max(100, 100);

        if !self.reset {
            self.motors.set_speed(-max_l, MotorSide::Left);
            self.motors.set_speed(max_r, MotorSide::Right);
            self.reset = true;
        };

        //self.motor_lerp(-max_l, max_r, 30);

        let ori_raw = self.gyro.0;
        if self.color.0 == Color::Black {
            let dir = Direction::match_orientation(ori_raw - self.gyro.1 as i32);
            self.current_node[dir] = true;
            //println!("current_node: {:?}", self.current_node);
        }
        if ori_raw <= 375 {
            return Pipeline::resolve(p);
        }

        for dir in DIRECTIONS {
            if !self.current_node[dir] {
                p.state.current_node[dir] = BotPossiblePath::NoPath;
            }
        }

        if self.current_node.iter().all(|v| !v) {
            //println!("Failed to scan Node!");
            self.reset = true;
            return Pipeline::resolve(p);
        }

        for dir in DIRECTIONS {
            p.intent
                .direction
                .set(dir, BusPriority::Low, self.current_node[dir]);
        }

        self.current_node = Default::default();

        /*
        println!(
            "North: {:?}; East: {:?}; South: {:?}; West: {:?};",
            p.intent.direction.get(Direction::North),
            p.intent.direction.get(Direction::East),
            p.intent.direction.get(Direction::South),
            p.intent.direction.get(Direction::West)
        );

         */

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
            println!("Drehe um!");
            self.turn_offset = self.gyro.0;
            p.state.play_sound = SoundType::Turn;
            self.count = 2; //pot niedriger, auf 1
            self.reset = true;
        };

        let (max_l, max_r) = self.to_max(100, 100);

        if self.count > 0 {
            self.motors.set_speed(-max_l, MotorSide::Left);
            self.motors.set_speed(-max_r, MotorSide::Right);
            self.count -= 1;

            return Pipeline::resolve(p);
        }

        let ori = self.gyro.0 - self.turn_offset;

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

    fn motor_corrected(&self, speed_l: i32, speed_r: i32) -> (i32, i32) {
        let out_l = speed_l;
        let out_r = self.throttle.2 * speed_r / self.throttle.1;
        (out_l.clamp(-100, 100), out_r.clamp(-100, 100))
    }

    fn to_max(&self, speed_l: i32, speed_r: i32) -> (i32, i32) {
        if speed_l == 0 && speed_r == 0 {
            return (0, 0);
        }

        let max_abs = speed_l.abs().max(speed_r.abs());
        let skalar = (100 << 15) / max_abs;

        let out_l = (self.throttle.1 * speed_l * skalar / 100) >> 15;
        let out_r = (self.throttle.2 * speed_r * skalar / 100) >> 15;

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
        (self.current_position.0 / 100, self.current_position.1 / 100)
    }

    pub fn update_odometry(&mut self) {
        self.motor_rotations.2 = self.motor_rotations.1; //mot.2 = prev mot rot

        let d_rot = self.motor_rotations.0.0 + self.motor_rotations.0.1; //delta rots_l + delta rots_r | r_l + r_r

        let distance = d_rot * WHEEL_SCOPE / 400;

        let ori = self.gyro.0 - self.gyro.1 as i32;
        let cos_v = Self::get_cos(ori) as i32;
        let sin_v = Self::get_sin(ori) as i32;

        self.current_position.0 += distance * cos_v;
        self.current_position.1 += distance * sin_v;
        // println!("{}: {} -- {} {:?}", d_rot / 2, distance, ori.rem_euclid(360), self.current_position);
    }

    fn apply_odometry<M>(&mut self, p: &mut Pipeline<M>) {
        p.state.position.1 = Direction::match_orientation(self.gyro.0 - self.gyro.1 as i32);

        let last_position = p.state.position;
        p.state.last_node.0 = last_position.0;

        let raw = self.get_coords_mm();
        // Rotate 45 degrees (1/√2 ≈ 181/256)
        let raw = ((raw.0 + raw.1) * 181 / 256, (raw.1 - raw.0) * 181 / 256);

        let parity_snap = |v: i32, same_color: bool| -> i32 {
            let units = (v.abs() + 250) / 500;
            let units = if (units % 2 == 0) == same_color {
                units
            } else {
                let alt_lo = units.saturating_sub(1);
                let alt_hi = units + 1;
                let d_lo = (alt_lo * 500 - v.abs()).abs();
                let d_hi = (alt_hi * 500 - v.abs()).abs();
                if d_lo <= d_hi { alt_lo } else { alt_hi }
            };
            units * v.signum()
        };

        let snapped = match (self.prev_node_color, self.last_node_color) {
            (Some(prev), Some(cur)) => {
                let same_color = prev == cur;
                (
                    parity_snap(raw.0, same_color),
                    parity_snap(raw.1, same_color),
                )
            }
            _ => {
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

        println!(
            "Pos: {:?} {:?}",
            p.state.position.0,
            (raw.0, raw.1)
        );

        self.current_position = (0, 0);
    }

    pub fn play_sound<M, I1, I2, I3>(&self, mut p: Pipeline<M>) -> Pipeline<(PlaySound, M)>
    where
        M: NotIn<PlaySound>
            + Contains<MoveScanNode, I1>
            + Contains<MoveScanNode, I2>
            + Contains<CommReceiveMessage, I3>,
    {
        if p.state.play_sound == SoundType::None {
            return Pipeline::resolve(p);
        }

        #[cfg(feature = "hardware")]
        let sound = match p.state.play_sound {
            SoundType::Turn => [(392.00, 350, 100), (392.00, 350, 100)],
            SoundType::Node => [(450.00, 350, 100), (350.00, 350, 100)],
            SoundType::Finished => [(600.00, 350, 100), (600.00, 350, 100)],
            SoundType::None => [(0.0, 0, 0), (0.0, 0, 0)],
        };

        //println!("Playing {:?}", p.state.play_sound);

        #[cfg(feature = "hardware")]
        sound::tone_sequence(&sound).unwrap().wait().unwrap();

        p.state.play_sound = SoundType::None;

        Pipeline::resolve(p)
    }
}
