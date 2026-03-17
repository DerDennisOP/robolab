#[cfg(feature = "hardware")]
use ev3dev_lang_rust::PowerSupply;

#[cfg(feature = "hardware")]
use ev3dev_lang_rust::sensors::{ColorSensor, GyroSensor, UltrasonicSensor};

#[cfg(feature = "hardware")]
use ev3dev_lang_rust::Driver;

#[cfg(feature = "hardware")]
use std::thread;

use std::time::Duration;

#[cfg(feature = "hardware")]
use std::fs::File;

#[cfg(feature = "hardware")]
use std::os::unix::fs::FileExt;

#[cfg(feature = "hardware")]
use ev3dev_lang_rust::Button;

#[cfg(feature = "hardware")]
use ev3dev_lang_rust::sound;

use crate::config::ColorCentroids;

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
    fn calibrate_rgb(&mut self) -> (ColorCentroids, i32);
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
    gyro: (GyroSensor, File),
    ultra: (UltrasonicSensor, File),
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

        let ultra_id = Driver::find_name_by_driver("lego-sensor", &["lego-ev3-us"])
            .map_err(|e| println!("Error Ultraschall def id: {e}"))
            .unwrap();

        let ultra = (
            UltrasonicSensor::find()
                .map_err(|e| println!("Error Farbe def hw: {e}"))
                .unwrap(),
            File::open(format!("/sys/class/lego-sensor/{}/bin_data", ultra_id))
                .map_err(|e| println!("Error Farbe def io: {e}"))
                .unwrap(),
        );

        let gyro_id = Driver::find_name_by_driver("lego-sensor", &["lego-ev3-gyro"])
            .map_err(|e| println!("Error Gyro def id: {e}"))
            .unwrap();

        let gyro = (
            GyroSensor::find()
                .map_err(|e| println!("Error Gyro def hw: {e}"))
                .unwrap(),
            File::open(format!("/sys/class/lego-sensor/{}/bin_data", gyro_id))
                .map_err(|e| println!("Error Gyro def io: {e}"))
                .unwrap(),
        );

        Self {
            power: PowerSupply::new().unwrap(),
            laser,
            gyro,
            ultra,
            delta_t: Duration::ZERO,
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

        for _ in 0..=1 {
            self.calibrate_orientation();
        }

        self.ultra
            .0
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

    fn calibrate_rgb(&mut self) -> (ColorCentroids, i32){
            //println!("bin in calibrate_rgb");
            let mut color_enum_tup = [(0, 0, 0, Color::White),(0, 0, 0, Color::Black),(0, 0, 0, Color::Blue),(0, 0, 0, Color::Red,)];
            while color_enum_tup[3].0 == 0{
                let mut button = Button::new().unwrap();
                button.process();
                if button.is_enter() && color_enum_tup[0].0 == 0{
                    let _ = sound::beep();
                    let (r, g, b) = self.read_rgb();
                    color_enum_tup[0].0 = r;
                    color_enum_tup[0].1 = g;
                    color_enum_tup[0].2 = b;
                    thread::sleep(Duration::from_millis(500)); 
                } else if button.is_enter() && color_enum_tup[1].1 == 0{
                    let _ = sound::beep();
                    let (r, g, b) = self.read_rgb();
                    color_enum_tup[1].0 = r;
                    color_enum_tup[1].1 = g;
                    color_enum_tup[1].2 = b;
                    thread::sleep(Duration::from_millis(500)); 
                } else if button.is_enter() && color_enum_tup[2].1 == 0{
                    let _ = sound::beep();
                    let (r, g, b) = self.read_rgb();
                    color_enum_tup[2].0 = r;
                    color_enum_tup[2].1 = g;
                    color_enum_tup[2].2 = b;
                    thread::sleep(Duration::from_millis(500)); 
                } else if button.is_enter() && color_enum_tup[3].1 == 0{
                    let _ = sound::beep();
                    let (r, g, b) = self.read_rgb();
                    color_enum_tup[3].0 = r;
                    color_enum_tup[3].1 = g;
                    color_enum_tup[3].2 = b;
                    thread::sleep(Duration::from_millis(500)); 
                }
            }

            //println!("color_enum_tup: {:?}", color_enum_tup);
            thread::sleep(Duration::from_millis(5000)); 

            let target_color: i32 = ((color_enum_tup[0].0 + color_enum_tup[1].0)
            + (color_enum_tup[0].1 + color_enum_tup[1].1)
            + (color_enum_tup[0].2 + color_enum_tup[1].2))
            / 2;
            
            (color_enum_tup, target_color)
        }

    fn simulate_rgb(&mut self, _rgb: (i32, i32, i32)) {
        panic!("Should not simulate RGB on real laser");
    }

    fn read_orientation(&mut self) -> i32 {
        let mut buf = [0u8; 2];
        self.gyro.1.read_at(&mut buf, 0).unwrap();
        i16::from_le_bytes(buf) as i32
    }

    fn calibrate_orientation(&mut self) {
        thread::sleep(Duration::from_millis(500));
        let mut gyro_cal = self.gyro.0.set_mode_gyro_cal();
        let mut gyro_ang = self.gyro.0.set_mode_gyro_ang();
        thread::sleep(Duration::from_millis(500));

        while !(gyro_cal.is_ok() || gyro_ang.is_ok()) {
            gyro_cal = self.gyro.0.set_mode_gyro_cal();
            gyro_ang = self.gyro.0.set_mode_gyro_ang();
            thread::sleep(Duration::from_millis(500));
        }
    }

    fn simulate_orientation(&mut self, _orientation: i32) {
        panic!("Should not simulate orientation on real gyro");
    }

    fn read_distance(&mut self) -> i32 {
        let mut buf = [0u8; 2];

        self.ultra.1.read_at(&mut buf, 0).unwrap();

        i16::from_le_bytes([buf[0], buf[1]]) as i32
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
    ultra: i32,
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
            panic!("Sensor should not be active");
        }

        self.calibrate_orientation();

        self.calibrate_rgb();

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
        self.ultra
    }

    fn simulate_distance(&mut self, distance: i32) {
        self.ultra = distance;
    }

    fn calibrate_rgb(&mut self) -> (ColorCentroids, i32){
        
        const MEAN_COLORS: ColorCentroids = [
            (25, 52, 14, Color::Black),
            (227, 341, 178, Color::White),
            (144, 57, 19, Color::Red),
            (27, 106, 68, Color::Blue),
        ];

        const TARGET_COLOR: i32 = ((MEAN_COLORS[0].0 + MEAN_COLORS[1].0)
            + (MEAN_COLORS[0].1 + MEAN_COLORS[1].1)
            + (MEAN_COLORS[0].2 + MEAN_COLORS[1].2))
            / 2;

        (MEAN_COLORS, TARGET_COLOR)
    }
}
