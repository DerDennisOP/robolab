use crate::sensors::Color;

#[cfg(feature = "hardware")]
pub(super) const WHEEL_DIAMETER: i32 = 56; // mm
#[cfg(not(feature = "hardware"))]
pub(super) const WHEEL_DIAMETER: i32 = 28; // mm
pub(super) const WHEEL_SCOPE: i32 = (std::f32::consts::PI * WHEEL_DIAMETER as f32).round() as i32;
#[cfg(not(feature = "hardware"))]
pub(super) const BASE_SPEED_FULL: i32 = 20;
#[cfg(not(feature = "hardware"))]
pub(super) const BASE_SPEED_LOW: i32 = 20;

#[cfg(feature = "hardware")]
pub(super) const BASE_SPEED_FULL: i32 = 10;
#[cfg(feature = "hardware")]
pub(super) const BASE_SPEED_LOW: i32 = 40;

pub(super) const BASE_SPEED_OFFSET_FULL: i32 = (BASE_SPEED_FULL as f32 * 0.92).round() as i32;
pub(super) const BASE_SPEED_OFFSET_LOW: i32 = (BASE_SPEED_LOW as f32 * 0.92).round() as i32;

pub(super) const SIN_LUT: [i16; 360] = [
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

pub(super) type ColorCentroids = [(i32, i32, i32, Color); 4];
pub(super) const MEAN_COLORS: ColorCentroids = [
    (25, 52, 14, Color::Black),
    (227, 341, 178, Color::White),
    (144, 57, 19, Color::Red),
    (27, 106, 68, Color::Blue),
];

pub(super) const TARGET_COLOR: i32 = ((MEAN_COLORS[0].0 + MEAN_COLORS[1].0)
    + (MEAN_COLORS[0].1 + MEAN_COLORS[1].1)
    + (MEAN_COLORS[0].2 + MEAN_COLORS[1].2))
    / 2;

#[cfg(not(feature = "hardware"))]
pub(super) const K_P: i32 = 160;
#[cfg(not(feature = "hardware"))]
pub(super) const K_D: i32 = 0;
#[cfg(not(feature = "hardware"))]
pub(super) const K_I: i32 = 20;

#[cfg(not(feature = "hardware"))]
pub(super) const CURVE_FILTER_ALPHA: i32 = 1000;
#[cfg(not(feature = "hardware"))]
pub(super) const CURVE_FILTER_BETA: i32 = 1000;

#[cfg(not(feature = "hardware"))]
pub(super) const SENSITIVITY_HIGH: i32 = 190; //mult von pid
#[cfg(not(feature = "hardware"))]
pub(super) const SENSITIVITY_LOW: i32 = 190; //mult von pid
                                             //
#[cfg(not(feature = "hardware"))]
pub(super) const THROTTLE_FULL: i32 = 80;
#[cfg(not(feature = "hardware"))]
pub(super) const THROTTLE_LOW: i32 = 80;

#[cfg(not(feature = "hardware"))]
pub(super) const CURVE_FACTOR_FULL: i32 = 0;
#[cfg(not(feature = "hardware"))]
pub(super) const CURVE_FACTOR_LOW: i32 = 0;

#[cfg(feature = "hardware")]
pub(super) const K_I: i32 = 4; // 0,000349 >> 21
#[cfg(feature = "hardware")]
pub(super) const K_P: i32 = 60;
#[cfg(feature = "hardware")]
pub(super) const K_D: i32 = 9;

pub(super) const LERP_ERROR_MAX: i32 = 800;

#[cfg(feature = "hardware")]
pub(super) const THROTTLE_FULL: i32 = 30; //| anpassbar
#[cfg(feature = "hardware")]
pub(super) const THROTTLE_LOW: i32 = 80;

pub(super) const BAT_FULL: i32 = 8_200_000;
pub(super) const BAT_LOW: i32 = 6_400_000;

#[cfg(feature = "hardware")]
pub(super) const SENSITIVITY_HIGH: i32 = 70; //mult von pid | anpassbar
#[cfg(feature = "hardware")]
pub(super) const SENSITIVITY_LOW: i32 = 230; //mult von pid
pub(super) const DT_NOM_US: i32 = 10_000;

pub(super) const D_FILTER_ALPHA: i32 = 1000; //"runden" von k_p 3

#[cfg(feature = "hardware")]
pub(super) const CURVE_FILTER_ALPHA: i32 = 900; // % anti merken der kurvengeschwindigkeit | anpassbar
#[cfg(feature = "hardware")]
pub(super) const CURVE_FILTER_BETA: i32 = 50; // % anti merken der kurvengeschwindigkeit | anpassbar

#[cfg(feature = "hardware")]
pub(super) const CURVE_FACTOR_FULL: i32 = 25;
#[cfg(feature = "hardware")]
pub(super) const CURVE_FACTOR_LOW: i32 = 55;

pub(super) const MIN_THROTTLE: i32 = -20; // -30
