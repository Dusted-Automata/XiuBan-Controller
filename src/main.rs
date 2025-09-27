mod control;
mod planning;
mod robots;
mod types;
mod utils;
pub mod ffi {
    #![allow(non_camel_case_types, non_snake_case, non_upper_case_globals)]
    include!("bindings.rs");
}
use robots::go1::Go1;

use crate::types::*;
// mod frame_controller;
// mod logger;
// mod path_controller;
// mod sensor_manager;
// mod types;

fn main() {
    let robot: Go1 = Go1.new();
    let waypoints: Vec<Ecef> = vec![
        Ecef::new(4100175.625135626, 476368.7899695045, 4846344.356704135),
        Ecef::new(4100209.6729529747, 476361.2681338759, 4846316.478097512),
        Ecef::new(4100218.5394949187, 476445.5598077707, 4846300.796185957),
        Ecef::new(4100241.72195791, 476441.0557096391, 4846281.753675706),
    ];
}
