use crate::types::*;
use nalgebra::{UnitQuaternion, Vector3};

pub struct Frame {
    pub orientation: UnitQuaternion<f64>,
    pub position: Vector3<f64>,
}

impl Frame {
    pub fn identity() -> Self {
        Self {
            orientation: UnitQuaternion::identity(), // or QuaternionD::identity()
            position: Vector3::zeros(),              // or Vec3d::zeros()
        }
    }
}

pub struct NEDFrame {
    pub frame: Frame,
    pub origin: Ecef,
}

pub struct Frames {
    pub local_frame: NEDFrame,
    pub global_frame: Frame,
}

impl Frames {
    pub fn init(&mut self, origin: Ecef) {
        self.local_frame = NEDFrame {
            frame: Frame::identity(),
            origin,
        }
    }
}
