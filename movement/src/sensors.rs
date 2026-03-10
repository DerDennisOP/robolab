#[cfg(feature = "hardware")]
use ev3dev_lang_rust::PowerSupply;

#[cfg(feature = "hardware")]
use ev3dev_lang_rust::sensors::{ColorSensor, GyroSensor, UltrasonicSensor};

use std::time::Duration;

#[derive(Default, Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub enum Color {
    Black = 0,
    #[default]
    White = 1,
    Red = 2,
    Blue = 3,
}

pub trait BotSensor {
    fn setup(&mut self);

    fn get_delta_t(&self) -> Duration;
    fn set_delta_t(&mut self, dt: Duration);

    fn read_battery(&mut self) -> i32;
    fn simulate_battery(&mut self, voltage: i32);

    fn read_rgb(&mut self) -> (i32, i32, i32);
    fn simulate_rgb(&mut self, rgb: (i32, i32, i32));

    fn read_orientation(&mut self) -> i32;
    fn simulate_orientation(&mut self, orientation: i32);

    fn read_distance(&mut self) -> i32;
    fn simulate_distance(&mut self, distance: i32);
}

#[cfg(feature = "hardware")]
#[derive(Debug, Clone)]
pub struct Sensors {
    power: PowerSupply,
    laser: ColorSensor,
    gyro: GyroSensor,
    dist: UltrasonicSensor,
    delta_t: Duration,
}

#[cfg(feature = "hardware")]
impl Default for Sensors {
    fn default() -> Self {
        Self {
            power: PowerSupply::new().unwrap(),
            laser: ColorSensor::find()
                .map_err(|e| println!("Error Farbe def: {e}"))
                .unwrap(),
            gyro: GyroSensor::find()
                .map_err(|e| println!("Error Gyro def: {e}"))
                .unwrap(),
            dist: UltrasonicSensor::find()
                .map_err(|e| println!("Error Untraschall def: {e}"))
                .unwrap(),
            delta_t: Duration::from_secs(1),
        }
    }
}

#[cfg(feature = "hardware")]
impl Sensors {
    pub fn new() -> Self {
        Self {
            ..Default::default()
        }
    }
}

#[cfg(feature = "hardware")]
impl BotSensor for Sensors {
    fn setup(&mut self) {
        self.laser
            .set_mode_rgb_raw()
            .map_err(|e| println!("Error Farbe: {e}"))
            .unwrap();

        self.gyro
            .set_mode_gyro_cal()
            .map_err(|e| println!("Error Gyro cal: {e}"))
            .unwrap();
        self.gyro
            .set_mode_gyro_ang()
            .map_err(|e| println!("Error Gyro ang: {e}"))
            .unwrap();

        self.dist
            .set_mode_us_si_cm()
            .map_err(|e| println!("Error Untraschall: {e}"))
            .unwrap();
    }

    fn get_delta_t(&self) -> Duration {
        self.delta_t
    }

    fn set_delta_t(&mut self, dt: Duration) {
        self.delta_t = dt;
    }

    fn read_battery(&mut self) -> i32 {
        self.power.get_voltage_now().unwrap()
    }

    fn simulate_battery(&mut self, _voltage: i32) {
        panic!("Should not simulate Battery on real powersupply");
    }

    fn read_rgb(&mut self) -> (i32, i32, i32) {
        self.laser.get_rgb().unwrap()
    }

    fn simulate_rgb(&mut self, _rgb: (i32, i32, i32)) {
        panic!("Should not simulate RGB on real laser");
    }

    fn read_orientation(&mut self) -> i32 {
        self.gyro.get_angle().unwrap()
    }

    fn simulate_orientation(&mut self, _orientation: i32) {
        panic!("Should not simulate orientation on real gyro");
    }

    fn read_distance(&mut self) -> i32 {
        self.dist.get_distance().unwrap()
    }

    fn simulate_distance(&mut self, _distance: i32) {
        panic!("Should not simulate distance on real ultrasonic");
    }
}

#[derive(Debug, Clone, Default)]
pub struct MockSensor {
    power: i32,
    laser: (i32, i32, i32),
    gyro: i32,
    dist: i32,
    delta_t: Duration,
    active: bool,
}

impl MockSensor {
    pub fn new() -> Self {
        Self {
            ..Default::default()
        }
    }
}

impl BotSensor for MockSensor {
    fn setup(&mut self) {
        if self.active {
            panic!("Laser should not be active");
        }

        self.active = true;
    }

    fn get_delta_t(&self) -> Duration {
        self.delta_t
    }

    fn set_delta_t(&mut self, dt: Duration) {
        self.delta_t = dt;
    }

    fn read_battery(&mut self) -> i32 {
        self.power
    }

    fn simulate_battery(&mut self, voltage: i32) {
        self.power = voltage;
    }

    fn read_rgb(&mut self) -> (i32, i32, i32) {
        self.laser
    }

    fn simulate_rgb(&mut self, rgb: (i32, i32, i32)) {
        self.laser = rgb;
    }

    fn read_orientation(&mut self) -> i32 {
        self.gyro
    }

    fn simulate_orientation(&mut self, orientation: i32) {
        self.gyro = orientation;
    }

    fn read_distance(&mut self) -> i32 {
        self.dist
    }

    fn simulate_distance(&mut self, distance: i32) {
        self.dist = distance;
    }
}
