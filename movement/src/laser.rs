use ev3dev_lang_rust::sensors::ColorSensor;

#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub enum Color {
    Black = 0,
    #[default]
    White = 1,
    Red = 2,
    Blue = 3,
}

pub trait BotLaser {
    fn setup(&mut self);
    fn read_rgb(&mut self) -> (i32, i32, i32);
}

#[derive(Debug, Clone)]
pub struct Laser {
    laser: ColorSensor,
}

impl Laser {
    pub fn new() -> Self {
        Self {
            laser: ColorSensor::find().unwrap(),
        }
    }
}

impl BotLaser for Laser {
    fn setup(&mut self) {
        self.laser.set_mode_rgb_raw().unwrap();
    }

    fn read_rgb(&mut self) -> (i32, i32, i32) {
        self.laser.get_rgb().unwrap()
    }
}

#[derive(Debug, Clone, Default)]
pub struct MockLaser {
    pub laser: (i32, i32, i32),
    active: bool,
}

impl MockLaser {
    pub fn new() -> Self {
        Self {
            ..Default::default()
        }
    }
}

impl BotLaser for MockLaser {
    fn setup(&mut self) {
        if self.active {
            panic!("Laser should not be active");
        }

        self.active = true;
    }

    fn read_rgb(&mut self) -> (i32, i32, i32) {
        self.laser
    }
}
