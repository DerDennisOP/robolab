use crate::config::*;

#[derive(Debug, Clone, Default)]
pub struct Pid {
    error_vec_sum: i32,
    error_vec_last_filtered: i32,
    smooth_deg: i32,
    last_deg: i32,
    pub d_rot: i32,
}

impl Pid {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn follow_line(&mut self, error: i32, dt_us: i32) -> (i32, i32) {
        let t = (self.smooth_deg.abs() * 50).min(LERP_ERROR_MAX);
        // println!("{}", t);

        // let k_p = K_P_LOW + (K_P_HIGH - K_P_LOW) * t / LERP_ERROR_MAX;
        // let k_d = K_D_LOW + (K_D_HIGH - K_D_LOW) * t / LERP_ERROR_MAX;

        let sensitivity =
            SENSITIVITY_LOW + (SENSITIVITY_HIGH - SENSITIVITY_LOW) * t / LERP_ERROR_MAX;
        let (k_p, k_d) = (K_P_HIGH, K_D_HIGH);

        let p_term: i32 = (k_p * error) >> 11;

        self.error_vec_sum = self
            .error_vec_sum
            .saturating_add(error * dt_us / DT_NOM_US)
            .clamp(-100_000, 100_000);

        let i_term: i32 = (K_I * self.error_vec_sum) >> 21;

        let filtered = (D_FILTER_ALPHA * error
            + (1000 - D_FILTER_ALPHA) * self.error_vec_last_filtered)
            / 1000;

        let d_term: i32 =
            ((k_d as i64 * (filtered - self.error_vec_last_filtered) as i64 * DT_NOM_US as i64)
                / (dt_us as i64 * 510)) as i32;

        self.error_vec_last_filtered = filtered;

        let deg = p_term + i_term + d_term;
        // deg = (deg * SENSITIVITY / 100).clamp(-150, 150);
        let deg_scaled = (deg * sensitivity / 100).clamp(-200, 200);

        let deg_abs = deg.abs();

        self.smooth_deg = if deg_abs > self.smooth_deg {
            (CURVE_FILTER_ALPHA * deg_abs + (1000 - CURVE_FILTER_ALPHA) * self.smooth_deg) / 1000
        } else {
            (CURVE_FILTER_BETA * deg_abs + (1000 - CURVE_FILTER_BETA) * self.smooth_deg) / 1000
        };

        self.last_deg = self.smooth_deg;

        let current_throttle = (THROTTLE - self.smooth_deg * CURVE_FACTOR / 8).max(MIN_THROTTLE);
        // let current_throttle = 70;

        // println!("{:?} {:?} {:?}", deg, self.smooth_deg, current_throttle);

        let mut speed_l = current_throttle + deg_scaled;
        let mut speed_r = current_throttle - deg_scaled;

        let hi = speed_l.max(speed_r);
        let lo = speed_l.min(speed_r);

        if hi > 100 {
            speed_l -= hi - 100;
            speed_r -= hi - 100;
        } else if lo < -100 {
            speed_l -= lo + 100;
            speed_r -= lo + 100;
        }

        speed_r = speed_r * BASE_SPEED_OFFSET / BASE_SPEED;
        // println!("{} {}", speed_l, speed_r);

        speed_l = speed_l.clamp(-100, 100);
        speed_r = speed_r.clamp(-100, 100);

        self.d_rot = (speed_l + speed_r) / 2;

        (speed_l, speed_r)
    }
}
