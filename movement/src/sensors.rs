#[cfg(feature = "hardware")]
use ev3dev_lang_rust::PowerSupply;

#[cfg(feature = "hardware")]
use ev3dev_lang_rust::sensors::{ColorSensor, GyroSensor, UltrasonicSensor};

#[cfg(feature = "hardware")]
use ev3dev_lang_rust::Driver;

use std::time::Duration;

#[cfg(feature = "hardware")]
use std::fs::File;

#[cfg(feature = "hardware")]
use std::os::unix::fs::FileExt;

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
    fn calibrate_orientation(&mut self);
    fn simulate_orientation(&mut self, orientation: i32);

    fn read_distance(&mut self) -> i32;
    fn simulate_distance(&mut self, distance: i32);
}

#[cfg(feature = "hardware")]
#[derive(Debug)]
pub struct Sensors {
    power: PowerSupply,
    laser: (ColorSensor, File),
    gyro: GyroSensor,
    dist: UltrasonicSensor,
    delta_t: Duration,
}

#[cfg(feature = "hardware")]
impl Default for Sensors {
    fn default() -> Self {
        let laser_id = Driver::find_name_by_driver("lego-sensor", &["lego-ev3-color"])
            .map_err(|e| println!("Error Farbe def id: {e}"))
            .unwrap();

        let laser = (
            ColorSensor::find()
                .map_err(|e| println!("Error Farbe def hw: {e}"))
                .unwrap(),
            File::open(format!("/sys/class/lego-sensor/{}/bin_data", laser_id))
                .map_err(|e| println!("Error Farbe def io: {e}"))
                .unwrap(),
        );

        Self {
            power: PowerSupply::new().unwrap(),
            laser,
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
            .0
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
            .set_mode_us_dist_cm()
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
        let mut buf = [0u8; 6];

        self.laser.1.read_at(&mut buf, 0).unwrap();

        let r = i16::from_le_bytes([buf[0], buf[1]]);
        let g = i16::from_le_bytes([buf[2], buf[3]]);
        let b = i16::from_le_bytes([buf[4], buf[5]]);

        (r as i32, g as i32, b as i32)
    }

    fn simulate_rgb(&mut self, _rgb: (i32, i32, i32)) {
        panic!("Should not simulate RGB on real laser");
    }

    fn read_orientation(&mut self) -> i32 {
        self.gyro.get_angle().unwrap()
    }

    fn calibrate_orientation(&mut self) {
        self.gyro
            .set_mode_gyro_cal()
            .map_err(|e| println!("Error Gyro cal in cal_ori: {e}"))
            .unwrap();
        self.gyro
            .set_mode_gyro_ang()
            .map_err(|e| println!("Error Gyro ang in cal_ori: {e}"))
            .unwrap();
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
    cal_gyro: i32,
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
        self.gyro - self.cal_gyro
    }

    fn calibrate_orientation(&mut self) {
        self.cal_gyro = self.gyro;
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
