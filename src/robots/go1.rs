use crate::control::trajectory_controller::LinearController;
use crate::ffi::root::UNITREE_LEGGED_SDK::*;
use crate::{robots::base::*, types::Velocity2d};
// use crate::bindings::

pub struct Go1 {
    pub robot_base: RobotBase<LinearController>,
    state: HighState,
    low_state: LowState,
    mode: Go1Mode,
    gait_type: GaitType,
    safe: Safety,
    cmd: HighCmd, // unsure about this
}

impl Go1 {
    pub fn new(robot_base: RobotBase<LinearController>) -> Self {
        Self { robot_base }
    }
}

impl Robot for Go1 {
    fn send_velocity_command(&mut self, _cmd: Velocity2d) {
        todo!()
    }

    fn read_state(&self) -> crate::types::PoseState {
        todo!()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GaitType {
    Idle,
    Trot,
    ClimbStair,
    TrotObstacle,
}

/// High-level behaviour modes.
///
/// Marked `#[non_exhaustive]` so new firmware states can be added
/// later without breaking downstream `match` expressions that use
/// a wildcard arm (`_ => { … }`).
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Go1Mode {
    /// Default stand.
    Idle,

    /// Force stand (controlled by `d_body_height` + YPR).
    ForceStand,

    /// Velocity-controlled walking (`velocity` + `yaw_speed`).
    TargetVelocityWalking,

    /// **reserved**.
    ReservedTargetPositionWalkin,

    /// **reserved**.
    ReservedPathModeWalking,

    StandDown,
    StandUp,
    DampingMode,
    RecoveryStand,

    /// Back-flip; **reserved**.
    BackflipReserved,

    /// jumpYaw, only left direction. Note, to use this mode, you need to set mode = 1 first.    
    JumpYaw,

    /// Straight-hand (requires `mode = 1` first).
    StraightHand,
}
