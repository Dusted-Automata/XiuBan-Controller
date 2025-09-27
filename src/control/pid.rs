// use std::ops::{Deref, DerefMut};
//
// use crate::types::RobotConfig;

#[derive(Default)]
struct PIDGains {
    k_p: f64,
    k_i: f64,
    k_d: f64,
}

#[derive(Default)]
pub struct PID {
    integral: f64,
    setpoint: f64,
    prev_error: f64,
    output_min: f64,
    output_max: f64,
    integral_min: f64,
    integral_max: f64,
    time: f64,

    gains: PIDGains,
}

impl PID {
    pub fn new(
        output_min: f64,
        output_max: f64,
        integral_min: f64,
        integral_max: f64,
        gains: PIDGains,
    ) -> Self {
        Self {
            gains,
            output_min,
            output_max,
            integral_min,
            integral_max,
            ..Default::default()
        }
    }

    pub fn update(&mut self, setpoint: f64, measured_value: f64, dt: f64) -> f64 {
        let error = setpoint - measured_value;
        let p_term = self.gains.k_p * error;

        self.integral += error * dt;
        self.integral = self.integral.clamp(self.integral_min, self.integral_max); // Apply Integeral limits (anti-windup) (unsure if this is it)
        let i_term = self.gains.k_i * self.integral;

        let mut derivative = 0.0;
        if dt > 0.0 {
            derivative = (error - self.prev_error) / dt;
        };
        let d_term = self.gains.k_d * derivative;
        let output = p_term + i_term + d_term;
        let output = output.clamp(self.output_min, self.output_max);

        self.prev_error = error;

        output
    }

    pub fn reset(&mut self) {
        self.prev_error = 0.0;
        self.integral = 0.0;
    }
}

// struct LinearPID {
//     pub pid: PID,
// }
//
// impl Deref for LinearPID {
//     type Target = PID;
//     fn deref(&self) -> &Self::Target {
//         &self.pid
//     }
// }
//
// impl DerefMut for LinearPID {
//     fn deref_mut(&mut self) -> &mut Self::Target {
//         &mut self.pid
//     }
// }
//
// impl LinearPID {
//     fn new(config: &RobotConfig, gains: PIDGains) -> Self {
//         Self {
//             pid: PID {
//                 output_min: config.kinematic_constraints.v_min,
//                 output_max: config.kinematic_constraints.v_max,
//                 gains,
//                 ..Default::default()
//             },
//         }
//     }
// }
//
// struct AngularPID {
//     pub pid: PID,
// }
//
// impl Deref for AngularPID {
//     type Target = PID;
//     fn deref(&self) -> &Self::Target {
//         &self.pid
//     }
// }
//
// impl DerefMut for AngularPID {
//     fn deref_mut(&mut self) -> &mut Self::Target {
//         &mut self.pid
//     }
// }
