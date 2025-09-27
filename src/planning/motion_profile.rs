use std::ops::{Deref, DerefMut};

pub struct MotionProfileBase {
    pub velocity: f64,
    pub acceleration: f64,
    pub v_max: f64,
    pub v_min: f64,
    pub a_max: f64,
    pub a_min: f64,
    pub setpoint: f64,
}

trait MotionProfile {
    fn calculate_velocity(&mut self, pos: f64, dt: f64) -> f64;
}

impl MotionProfileBase {
    pub fn new(v_max: f64, v_min: f64, a_max: f64, a_min: f64) -> Self {
        Self {
            velocity: 0.0,
            acceleration: 0.0,
            v_max,
            v_min,
            a_max,
            a_min,
            setpoint: 0.0,
        }
    }

    pub fn symmetric(v_max: f64, a_max: f64) -> Self {
        Self::new(v_max, -v_max, a_max, -a_max)
    }

    pub fn with_min_accel(v_max: f64, v_min: f64, a_max: f64) -> Self {
        Self::new(v_max, v_min, a_max, -a_max)
    }

    pub fn reset(&mut self) {
        self.velocity = 0.0;
        self.acceleration = 0.0;
    }

    pub fn set_setpoint(mut self, setpoint: f64) {
        self.setpoint = setpoint;
    }
}

pub struct TrapezoidalProfile {
    base: MotionProfileBase,
}

impl Deref for TrapezoidalProfile {
    type Target = MotionProfileBase;
    fn deref(&self) -> &Self::Target {
        &self.base
    }
}

impl DerefMut for TrapezoidalProfile {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.base
    }
}

impl TrapezoidalProfile {
    pub fn new(v_max: f64, v_min: f64, a_max: f64, a_min: f64) -> Self {
        Self {
            base: MotionProfileBase::new(v_max, v_min, a_max, a_min),
        }
    }

    pub fn symmetric(v_max: f64, a_max: f64) -> Self {
        Self {
            base: MotionProfileBase::symmetric(v_max, a_max),
        }
    }

    pub fn with_min_accel(v_max: f64, v_min: f64, a_max: f64) -> Self {
        Self {
            base: MotionProfileBase::with_min_accel(v_max, v_min, a_max),
        }
    }
}

impl MotionProfile for TrapezoidalProfile {
    fn calculate_velocity(&mut self, pos: f64, dt: f64) -> f64 {
        let error = self.setpoint - pos;

        // All base fields are accessible directly
        if error.abs() < 0.1 {
            self.velocity = 0.0;
        } else {
            // Use v_max, a_max etc. directly
            let target_vel = if error > 0.0 { self.v_max } else { self.v_min };

            if (target_vel - self.velocity).abs() > self.a_max * dt {
                self.acceleration = if target_vel > self.velocity {
                    self.a_max
                } else {
                    self.a_min
                };
                self.velocity += self.acceleration * dt;
            } else {
                self.velocity = target_vel;
                self.acceleration = 0.0;
            };
        };

        self.velocity
    }
}

pub fn run_motion_profile<T: MotionProfile>(profile: &mut T, position: f64, dt: f64) -> f64 {
    profile.calculate_velocity(position, dt)
}
