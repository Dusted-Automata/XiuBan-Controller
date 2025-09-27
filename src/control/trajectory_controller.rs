use crate::planning::motion_profile::TrapezoidalProfile;
use crate::types::{RobotConfig, Velocity2d};

use super::pid::PID;

pub trait TrajectoryController {
    fn get_cmd(&mut self) -> Velocity2d;
    fn get_accel(&self) -> f64;
}

pub struct LinearController {
    linear_pid: PID,
    angular_pid: PID,
    trajectory_time: f64,
    goal_tolerance: f64,
    linear_profile: TrapezoidalProfile,
}

impl LinearController {
    fn new(linear_pid: PID, angular_pid: PID, config: RobotConfig) -> Self {
        Self {
            linear_pid,
            angular_pid,
            trajectory_time: 0.0,
            goal_tolerance: 0.75,
            linear_profile: TrapezoidalProfile::new(
                config.kinematic_constraints.v_max,
                config.kinematic_constraints.v_min,
                config.kinematic_constraints.a_max,
                config.kinematic_constraints.a_min,
            ),
        }
    }
}

impl TrajectoryController for LinearController {
    fn get_cmd(&mut self) -> Velocity2d {
        todo!()
    }

    fn get_accel(&self) -> f64 {
        todo!()
    }
}
