use crate::mockmap_impl::{MockMap, NODE_SIZE, OBSTACLE_SIZE, PATH_WIDTH};
use crate::mockmap_parser::MockMapNodeVec;
use ::rand::rng;
use brain::brain_impl::{Brain, INTERVAL_FREQ};
use bus::bus::Direction;
use lazy_static::lazy_static;
use macroquad::prelude::*;
use movement::sensors::Color;
use rand_distr::{Distribution, Normal};
use std::collections::HashMap;
use std::f32::consts::PI;
use std::time;

const PATH_GRADIENT: f32 = 1.;

lazy_static! {
    static ref MEAN_COLORS: HashMap<Color, (i32, i32, i32)> = {
        let mut m = HashMap::new();
        m.insert(Color::Black, (25, 52, 14));
        m.insert(Color::White, (227, 341, 178));
        m.insert(Color::Red, (144, 57, 19));
        m.insert(Color::Blue, (27, 106, 68));
        m
    };
}

const BOT_WIDTH: f32 = 131.;
const BOT_LENGTH: f32 = 195.;
const BOT_LASER: f32 = 80.;
const BOT_LASER_STEPS: u64 = 10;
const BOT_WHEEL_RADIUS: f32 = 14.;
const BOT_WHEEL_WIDTH: f32 = 29.;
const BOT_WHEEL_AXIS: f32 = 95.;

const BOT_WHEEL_RPM_MAX: f32 = 138.;
const BOT_WHEEL_RPM_MAX_OFFSET: f32 = 6.;
const BOT_WHEEL_CURVATURE: f32 = 0.6;
const BOT_WHEEL_CUTOFF: f32 = 0.05;
const BOT_ACCEL_TIME_CONSTANT: f32 = 0.05; // 1.4s till 90% of max speed: -1.4 / ln(1 - 0.9)
const BOT_DEACEEL_TIME_CONSTANT: f32 = 0.05;

pub(super) const SIMULATION_STEP_DURATION: time::Duration = time::Duration::from_millis(1);
pub(super) const SIMULATION_FACTOR: u32 = 5;
const SIMULATION_TIMEOUT: f32 = 1800.;

pub(super) type BotPosition = ((f32, f32), f32);

pub(super) struct Mock {
    map: MockMap,
    bot: Brain,
    bot_position: BotPosition,
    bot_velocity: (f32, f32),
    bot_wheel_rotations: (f32, f32),
    simulation_step: u64,
    bot_unresponsive: u64,
    last_laser: Option<(f32, f32)>,
    last_laser_color: Option<(i32, i32, i32)>,
    last_thinking_position: (f32, f32),
    is_crashed: bool,
}

impl Mock {
    pub fn new(map: MockMap, mut bot: Brain) -> Self {
        let bot_position = if let Some(bot_start) = map.start {
            let bot_rotation = match bot_start.1 {
                Direction::North => 0.,
                Direction::East => PI / 2.,
                Direction::South => PI,
                Direction::West => PI * (3. / 2.),
            };

            (bot_start.0, bot_rotation)
        } else {
            ((0., 0.), 0.)
        };

        let planet_name = map.name.as_bytes();
        bot.state.init.name[..planet_name.len()].copy_from_slice(planet_name);

        let mut this = Self {
            map,
            bot,
            bot_position,
            bot_velocity: (0., 0.),
            bot_wheel_rotations: (0., 0.),
            simulation_step: 0,
            bot_unresponsive: 0,
            last_laser: None,
            last_laser_color: None,
            last_thinking_position: (0., 0.),
            is_crashed: false,
        };

        this.mock_sensors();
        this.bot.m.setup();
        this
    }

    pub fn get_laser(&mut self) -> MockMapNodeVec {
        if let Some(last_laser) = self.last_laser {
            return last_laser;
        }

        let offset_laser = 1. - ((BOT_LENGTH - BOT_LASER) / BOT_LENGTH);
        let transform_matrix =
            Mat4::from_translation(vec3(self.bot_position.0.0, self.bot_position.0.1, 0.0))
                * Mat4::from_axis_angle(vec3(0.0, 0.0, 1.0), self.bot_position.1)
                * Mat4::from_scale(vec3(BOT_WIDTH, BOT_LENGTH, 1.0));

        let laser = transform_matrix * vec4(0., -offset_laser, 0., 1.);
        let laser = (laser.x, laser.y);

        self.last_laser = Some(laser);
        laser
    }

    fn get_laser_on_node(&mut self) -> Option<(i32, i32, i32)> {
        let (px, py) = self.get_laser();
        let max_dist = NODE_SIZE / 2.;

        for node in self.map.nodes.iter() {
            let (x, y) = node.0;

            let dx = (x - px).abs();
            let dy = (y - py).abs();

            if dx <= max_dist && dy <= max_dist {
                self.last_thinking_position = (x, y);
                return Some(MEAN_COLORS[&node.1.clone()]);
            }
        }

        None
    }

    fn get_laser_path_color(&mut self) -> (i32, i32, i32) {
        let (px, py) = self.get_laser();

        let c1 = MEAN_COLORS[&Color::Black];
        let c2 = MEAN_COLORS[&Color::White];

        let calc_c = |t: f32| -> (i32, i32, i32) {
            let lerp = |a: i32, b: i32| -> i32 {
                ((a as f32 * (1.0 - t)) + (b as f32 * t)).round() as i32
            };
            (lerp(c1.0, c2.0), lerp(c1.1, c2.1), lerp(c1.2, c2.2))
        };

        for edge in self.map.edges.iter() {
            for window in edge.windows(2) {
                let (x1, y1) = window[0];
                let (x2, y2) = window[1];

                let dx = x2 - x1;
                let dy = y2 - y1;
                let l2 = dx * dx + dy * dy;

                let dist_sq = if l2 == 0.0 {
                    (px - x1).powi(2) + (py - y1).powi(2)
                } else {
                    let t = ((px - x1) * dx + (py - y1) * dy) / l2;
                    let t_clamped = t.clamp(0.0, 1.0);
                    let closest_x = x1 + t_clamped * dx;
                    let closest_y = y1 + t_clamped * dy;
                    (px - closest_x).powi(2) + (py - closest_y).powi(2)
                };

                let dist = dist_sq.sqrt();
                if dist <= (PATH_WIDTH + PATH_GRADIENT) {
                    let dist_grad = ((dist - PATH_WIDTH) / PATH_GRADIENT).clamp(0.0, 1.0);
                    return calc_c(dist_grad);
                }
            }
        }

        c2
    }

    pub fn get_laser_color(&mut self) -> (i32, i32, i32) {
        if let Some(laser_color) = self.last_laser_color {
            return laser_color;
        }

        let mut color = if let Some(node_color) = self.get_laser_on_node() {
            node_color
        } else {
            self.get_laser_path_color()
        };

        color = Self::rng_normal_rgb(color, 1. + (2. * self.get_mock_dt()));

        self.last_laser_color = Some(color);
        color
    }

    fn rng_normal_rgb(mean: (i32, i32, i32), std: f32) -> (i32, i32, i32) {
        let sample_channel = |m: i32| -> i32 {
            let normal = Normal::new(m as f32, std).unwrap();
            let val: f32 = normal.sample(&mut rng());
            val.round()
                .clamp(0., 1050.)
                .clamp(m as f32 - 10., m as f32 + 10.) as i32
        };

        (
            sample_channel(mean.0),
            sample_channel(mean.1),
            sample_channel(mean.2),
        )
    }

    fn rng_normal_accel_factor() -> f32 {
        let normal = Normal::new(1., 0.005).unwrap();
        let val: f32 = normal.sample(&mut rng());
        val.clamp(0.95, 1.05)
    }

    // fn rng_normal_distance_factor() -> f32 {
    //     let normal = Normal::new(1., 0.1).unwrap();
    //     let val: f32 = normal.sample(&mut rng());
    //     val.round().clamp(0.8, 1.2)
    // }

    fn simulate_ray_length(&mut self) -> i32 {
        let rotation = self.bot_position.1;
        let (bx, by) = self.get_laser();

        let max_range = 255.;
        let mut closest_dist = max_range;

        let dir_x = (rotation - (PI / 2.)).cos();
        let dir_y = (rotation - (PI / 2.)).sin();

        for obstacle in self.map.obstacles.iter() {
            let (ox, oy) = obstacle;

            let vx = ox - bx;
            let vy = oy - by;

            let t = vx * dir_x + vy * dir_y;

            if t < 0. {
                continue;
            }

            let closest_x = bx + t * dir_x;
            let closest_y = by + t * dir_y;

            let dx = ox - closest_x;
            let dy = oy - closest_y;
            let dist_sq = dx * dx + dy * dy;

            let radius_sq = OBSTACLE_SIZE * OBSTACLE_SIZE;

            if dist_sq <= radius_sq {
                let offset = (radius_sq - dist_sq).sqrt();
                let hit_dist = t - offset;

                if hit_dist >= 0. && hit_dist < closest_dist {
                    closest_dist = hit_dist;
                }
            }
        }

        10 * closest_dist.round() as i32
    }

    fn get_mock_dt(&self) -> f32 {
        (self.simulation_step as f32 * SIMULATION_STEP_DURATION.as_millis() as f32 / 1000.) / 600.
    }

    fn mock_battery(&self) -> i32 {
        8_000_000 - (2_000_000. * self.get_mock_dt()).round() as i32
    }

    fn mock_sensors(&mut self) {
        let laser_rgb = self.get_laser_color();

        let mut orientation = -(self.bot_position.1 * 180. / PI).round() as i32;
        orientation -= (self.get_mock_dt() * 20.).round() as i32;

        let distance = self.simulate_ray_length();

        self.bot.m.sensor.simulate_battery(self.mock_battery());
        self.bot.m.sensor.simulate_rgb(laser_rgb);
        self.bot.m.sensor.simulate_orientation(orientation);
        self.bot.m.sensor.simulate_distance(distance);

        let part_wheel_radius = (
            (self.bot_wheel_rotations.0 / (2. * PI) * 100.).round() as i32,
            (self.bot_wheel_rotations.1 / (2. * PI) * 100.).round() as i32,
        );

        self.bot.m.motors.simulate_rotations(part_wheel_radius);
    }

    fn calculate_next_position(&mut self) {
        let dt = SIMULATION_STEP_DURATION.as_secs_f32();
        let battery_factor = self.mock_battery() as f32 / 8_000_000.;
        let speed_curve = |x: f32| -> f32 {
            let mut neg = false;

            if x < 0. {
                neg = true;
            }

            let mut curve = x.abs().powf(1. - BOT_WHEEL_CURVATURE) * battery_factor;

            if curve <= BOT_WHEEL_CUTOFF {
                return 0.;
            }

            if neg {
                curve = -curve;
            }

            curve
        };

        let (target_rp_raw, target_lp_raw) = self.bot.m.motors.get_speed();
        let target_lp = speed_curve(target_lp_raw.clamp(-100, 100) as f32 / 100.).clamp(-1., 1.);
        let target_rp = speed_curve(target_rp_raw.clamp(-100, 100) as f32 / 100.).clamp(-1., 1.);

        let max_v_base = (2. * std::f32::consts::PI * BOT_WHEEL_RADIUS) / 60.;

        let max_v_l = BOT_WHEEL_RPM_MAX * max_v_base * Self::rng_normal_accel_factor();
        let max_v_r = (BOT_WHEEL_RPM_MAX - BOT_WHEEL_RPM_MAX_OFFSET)
            * max_v_base
            * Self::rng_normal_accel_factor();

        let accel_factor_up = 1. - (-dt / BOT_ACCEL_TIME_CONSTANT).exp();
        let accel_factor_down = 1. - (-dt / BOT_DEACEEL_TIME_CONSTANT).exp();

        let goal_v_l = target_lp * max_v_l;
        let goal_v_r = target_rp * max_v_r;

        let get_factor = |current: f32, target: f32| {
            let dv = target - current;
            if current.abs() > target.abs() && (current * dv) < 0.0 {
                accel_factor_down
            } else {
                accel_factor_up
            }
        };

        self.bot_velocity.0 +=
            (goal_v_l - self.bot_velocity.0) * get_factor(self.bot_velocity.0, goal_v_l);
        self.bot_velocity.1 +=
            (goal_v_r - self.bot_velocity.1) * get_factor(self.bot_velocity.1, goal_v_r);

        let (v_l, v_r) = self.bot_velocity;
        let ((mut x, mut y), mut theta) = self.bot_position;
        let bot_axis = BOT_WIDTH - BOT_WHEEL_WIDTH;
        let v_li = (v_r + v_l) / 2.;
        let v_a = (v_r - v_l) / bot_axis;

        if v_a.abs() < 1e-6 {
            x += v_li * theta.sin() * dt;
            y += v_li * theta.cos() * dt;
        } else {
            let radius = v_li / v_a;
            let delta_theta = v_a * dt;

            x += -radius * ((theta + delta_theta).cos() - theta.cos());
            y += -radius * ((theta + delta_theta).sin() - theta.sin());
            theta += delta_theta;
        }

        self.bot_position = ((x, y), theta);

        let (p_l, p_r) = self.bot_wheel_rotations;
        let dp_l = (v_l * dt) / BOT_WHEEL_RADIUS;
        let dp_r = (v_r * dt) / BOT_WHEEL_RADIUS;

        self.bot_wheel_rotations = (p_l + dp_l, p_r + dp_r);
    }

    pub fn render_bot(&mut self, size_factor: f32) {
        let height = size_factor * BOT_LENGTH;
        let width = size_factor * BOT_WIDTH;
        let width_wheel = size_factor * (BOT_WIDTH - BOT_WHEEL_WIDTH);
        let offset_wheel_axis = 1. - ((BOT_LENGTH - BOT_WHEEL_AXIS) / BOT_LENGTH);
        let center_x = size_factor * self.bot_position.0.0;
        let center_y = size_factor * self.bot_position.0.1;

        let params_chassi = DrawRectangleParams {
            offset: Vec2 {
                x: 0.5,
                y: offset_wheel_axis,
            },
            rotation: self.bot_position.1,
            color: ORANGE,
        };

        draw_rectangle_ex(center_x, center_y, width, height, params_chassi);

        let params_axsis = DrawRectangleParams {
            offset: Vec2 { x: 0.5, y: 0. },
            rotation: self.bot_position.1,
            color: DARKGRAY,
        };

        draw_rectangle_ex(center_x, center_y, width_wheel, 3., params_axsis);

        let laser = self.get_laser();

        draw_circle(size_factor * laser.0, size_factor * laser.1, 3., RED);
    }

    pub fn get_simualtion_time(&self) -> time::Duration {
        time::Duration::from_millis(
            self.simulation_step * SIMULATION_STEP_DURATION.as_millis() as u64,
        )
    }

    pub fn render_sensors(&mut self, size_factor: f32) {
        let time_str = format!("{}s", self.get_simualtion_time().as_millis() as f32 / 1000.);
        draw_text(
            &time_str,
            size_factor * 50.,
            size_factor * 120.,
            size_factor * 100.,
            LIGHTGRAY,
        );

        let laser_color = self.get_laser_color();
        draw_circle(
            size_factor * 500.,
            size_factor * 100.,
            size_factor * 80.,
            macroquad::color::Color {
                r: (laser_color.0 as f32 / 400.),
                g: (laser_color.1 as f32 / 400.),
                b: (laser_color.2 as f32 / 400.),
                a: 1.,
            },
        );

        let thinking_position = self.bot.m.current_position;
        draw_circle(
            size_factor * (self.last_thinking_position.0 - (thinking_position.1 >> 8) as f32),
            size_factor * (self.last_thinking_position.1 - (thinking_position.0 >> 8) as f32),
            size_factor * 8.,
            GREEN,
        );
    }

    pub fn hit_obstacle(&mut self) -> bool {
        let (px, py) = self.get_laser();

        self.map.obstacles.iter().any(|obstacle| {
            let (x, y) = obstacle;

            let dx = x - px;
            let dy = y - py;

            let distance_squared = dx.powi(2) + dy.powi(2);
            let radius_squared = (OBSTACLE_SIZE / 4.).powi(2);

            distance_squared <= radius_squared
        })
    }

    pub fn check_crashed(&mut self) -> bool {
        if self.is_crashed {
            return true;
        }

        self.simulation_step += 1;

        let motor_speed = self.bot.m.motors.get_speed();

        if motor_speed.0 == 0 && motor_speed.1 == 0 {
            self.bot_unresponsive += 1;
        } else {
            self.bot_unresponsive = 0;
        }

        if self.hit_obstacle() {
            return true;
        }

        if self.simulation_step
            > (SIMULATION_TIMEOUT / SIMULATION_STEP_DURATION.as_secs_f32()).round() as u64
        {
            return true;
        }

        if self.bot_unresponsive > (30. / SIMULATION_STEP_DURATION.as_secs_f32()).round() as u64 {
            return true;
        }

        false
    }

    fn is_bot_update(&mut self) -> bool {
        self.simulation_step.is_multiple_of(
            INTERVAL_FREQ.as_millis() as u64 / SIMULATION_STEP_DURATION.as_millis() as u64,
        )
    }

    pub fn simulate(&mut self, enable_render: bool) {
        if self.is_crashed {
            return;
        }

        if self.is_bot_update() {
            let t = time::Instant::now();

            self.bot.update(INTERVAL_FREQ);

            self.simulation_step += (SIMULATION_FACTOR as f32
                * (time::Instant::now() - t).as_secs_f32()
                / SIMULATION_STEP_DURATION.as_secs_f32())
            .round() as u64;
        }

        self.calculate_next_position();
        self.mock_sensors();
        self.is_crashed = self.check_crashed();

        if enable_render {
            self.render();
        }

        self.invalidate()
    }

    pub fn render(&mut self) {
        let size_factor = self.map.get_render_factor();

        self.map.render();
        self.render_bot(size_factor);
        self.render_sensors(size_factor);
    }

    pub fn invalidate(&mut self) {
        self.map.invalidate();

        if self.simulation_step.is_multiple_of(BOT_LASER_STEPS) {
            self.last_laser = None;
            self.last_laser_color = None;
        }
    }
}
