use ev3dev_lang_rust::sensors::ColorSensor;
use ev3dev_lang_rust::sensors::GyroSensor;

#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub enum Color {
    Black = 0,
    #[default]
    White = 1,
    Red = 2,
    Blue = 3,
}

pub trait BotSensor {
    fn setup(&mut self);
    fn get_delta_t(&self) -> f32;
    fn set_delta_t(&mut self, dt: f32);
    fn read_rgb(&mut self) -> (i32, i32, i32);
    fn simulate_rgb(&mut self, rgb: (i32, i32, i32));
    fn read_orientation(&mut self) -> i32;
    fn simulate_orientation(&mut self, orientation: i32);
}

#[derive(Debug, Clone)]
pub struct Sensors {
    laser: ColorSensor,
    gyro: GyroSensor,
    delta_t: f32,
}

impl Default for Sensors {
    fn default() -> Self {
        Self {
            laser: ColorSensor::find().unwrap(),
            gyro: GyroSensor::find().unwrap(),
            delta_t: 1.,
        }
    }
}

impl Sensors {
    pub fn new() -> Self {
        Self {
            ..Default::default()
        }
    }
}

impl BotSensor for Sensors {
    fn setup(&mut self) {
        self.laser.set_mode_rgb_raw().unwrap();
        self.gyro.set_mode_gyro_cal().unwrap();
        self.gyro.set_mode_gyro_ang().unwrap();
    }

    fn get_delta_t(&self) -> f32 {
        self.delta_t
    }

    fn set_delta_t(&mut self, dt: f32) {
        self.delta_t = dt;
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
}

#[derive(Debug, Clone, Default)]
pub struct MockSensor {
    laser: (i32, i32, i32),
    gyro: i32,
    delta_t: f32,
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

    fn get_delta_t(&self) -> f32 {
        self.delta_t
    }

    fn set_delta_t(&mut self, dt: f32) {
        self.delta_t = dt;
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
}
