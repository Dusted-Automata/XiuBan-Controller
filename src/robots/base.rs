use crate::control::trajectory_controller::TrajectoryController;
use crate::planning::robot_path::RobotPath;
use crate::types::*;
use crate::utils::frames::Frames;
use std::sync::atomic::AtomicBool;

pub trait Robot {
    fn send_velocity_command(&mut self, cmd: Velocity2d);
    fn read_state(&self) -> PoseState;
}

pub struct RobotBase<C: TrajectoryController> {
    running: AtomicBool, // needs to be atomic
    pause: AtomicBool,   // needs to be atomic
    // period: miliseconds;
    pub pose_state: PoseState,
    pub trajectory_controller: C,
    pub frames: Frames,
    pub config: RobotConfig,
    pub path: RobotPath,
    // pub logger: Logger,
    // pub sensor_mgr: SensorManager,
    // pub path_controller: PathController,
}

// impl<C: TrajectoryController> RobotBase<C> {
//     pub fn default_control_loop(&mut self) {
//         let mut pose_s = self.read_state();
//         pose_s.velocity.linear *= 1.0 / self.config.control_loop_hz as f64;
//         pose_s.velocity.angular *= 1.0 / self.config.control_loop_hz as f64;
//         // sensor_manager.consume();
//         // self.frames.move_in_local_frame(pose_s.velocity);
//         // self.logger.save();
//         let cmd = self.trajectory_controller.get_cmd();
//         self.send_velocity_command(cmd);
//
//         // clock.increment;
//         // thread.sleep(clock);
//
//         // if clock::now() > clock.next + self.period) {
//         //     self.logger.err!("control-loop overrun");
//         // }
//     }
// }
