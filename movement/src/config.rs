use crate::sensors::Color;

pub(super) const WHEEL_RADIUS: i32 = 14;
pub(super) const BASE_SPEED: i32 = 60;
pub(super) const BASE_SPEED_OFFSET: i32 = (BASE_SPEED as f32 * 0.92).round() as i32;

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
    (24, 49, 12, Color::Black),
    (223, 335, 173, Color::White),
    (156, 50, 19, Color::Red),
    (32, 123, 76, Color::Blue),
];


#[cfg(not(feature = "hardware"))]
pub(super) const K_P: i32 = 30; // 0,03515625 >> 8
#[cfg(not(feature = "hardware"))]
pub(super) const K_D: i32 = 0; // 0,03515625 >> 9
#[cfg(not(feature = "hardware"))]
pub(super) const K_I: i32 = 50; // 0,000349 >> 20

#[cfg(feature = "hardware")]
pub(super) const K_P: i32 = 15; // 0,03515625 >> 8
#[cfg(feature = "hardware")]
pub(super) const K_I: i32 = 1000; // 0,000349 >> 20
#[cfg(feature = "hardware")]
pub(super) const K_D: i32 = 10; // 0,03515625 >> 9

pub(super) const THROTTLE: i32 = 100;
pub(super) const SENSITIVITY: i32 = 1;
pub(super) const DT_NOM_US: i32 = 15_000;

// IIR low-pass for the D-term: filtered = (ALPHA * raw + (DEN - ALPHA) * prev) / DEN
// α = ALPHA/DEN = 3/8 = 0.375  →  ~65ms time-constant at 15ms/tick
pub(super) const D_FILTER_ALPHA: i32 = 3;
pub(super) const D_FILTER_DEN: i32 = 8;

// Curve slowdown: throttle is reduced by smooth_deg * CURVE_FACTOR.
// CURVE_FILTER: IIR smoothing on deg magnitude, α = 1/4 → ~45ms time-constant.
// CURVE_FACTOR: how aggressively the bot slows on curves (higher = slower).
// MIN_THROTTLE: floor so the bot never completely stalls mid-line.
pub(super) const CURVE_FILTER_ALPHA: i32 = 1;
pub(super) const CURVE_FILTER_DEN: i32 = 16; // α = 1/16 → ~225ms time-constant, ignores PID oscillations
pub(super) const CURVE_FACTOR: i32 = 2;
pub(super) const MIN_THROTTLE: i32 = 30;

