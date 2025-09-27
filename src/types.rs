use nalgebra::{UnitQuaternion, Vector3};
use std::{
    f64::consts::PI,
    ops::{Add, AddAssign, Sub, SubAssign},
};

pub fn to_radian(degrees: f64) -> f64 {
    degrees * (PI / 180.0)
}

pub struct Velocity2d {
    pub angular: Vector3<f64>,
    pub linear: Vector3<f64>,
}

pub struct Pose {
    point: Ecef,
    orientation: UnitQuaternion<f64>,
}

pub struct PoseState {
    pub position: Ecef,
    pub orientation: UnitQuaternion<f64>,
    pub velocity: Velocity2d,
    pub dt: f64,
}

pub struct RobotConfig {
    pub control_loop_hz: i32,
    pub kinematic_constraints: KinematicConstraints,
}

pub struct MotionConstraints {
    pub max_velocity: f64,
    pub max_acceleration: f64,
    pub max_deceleration: f64,
    pub max_jerk: f64,
}

struct KinematicConstraints {
    pub v_max: f64,       // max linear velocity (m/s)
    pub v_min: f64,       // min linear velocity (m/s)
    pub omega_max: f64,   // max angular velocity (rad/s)
    pub omega_min: f64,   // min angular velocity (rad/s)
    pub a_max: f64,       // max linear acceleration (m/s^2)
    pub a_min: f64,       // max linear deceleration (m/s^2), possibly negative
    pub alpha_max: f64,   // max angular acceleration
    pub j_max: f64,       // max Linear jerk (m/s^3)
    pub j_omega_max: f64, // max Angular jerk (m/s^3)
}

#[derive(Debug, Clone, Copy)]
pub struct LLH {
    v: Vector3<f64>,
}

impl LLH {
    pub fn new() -> Self {
        Self {
            v: Vector3::zeros(),
        }
    }

    pub fn from_coords(lat: f64, lon: f64, h: f64) -> Self {
        Self {
            v: Vector3::new(lat, lon, h),
        }
    }

    pub fn from_vector(vec: Vector3<f64>) -> Self {
        Self { v: vec }
    }

    pub fn lat(&self) -> f64 {
        self.v.x
    }

    pub fn lon(&self) -> f64 {
        self.v.y
    }

    pub fn alt(&self) -> f64 {
        self.v.z
    }

    pub fn lat_mut(&mut self) -> &mut f64 {
        &mut self.v.x
    }

    pub fn lon_mut(&mut self) -> &mut f64 {
        &mut self.v.y
    }

    pub fn alt_mut(&mut self) -> &mut f64 {
        &mut self.v.z
    }

    pub fn raw(&self) -> &Vector3<f64> {
        &self.v
    }
}

impl Sub<&LLH> for &LLH {
    type Output = Vector3<f64>;

    fn sub(self, other: &LLH) -> Vector3<f64> {
        self.v - other.v
    }
}

impl Add<&Vector3<f64>> for &LLH {
    type Output = LLH;

    fn add(self, other: &Vector3<f64>) -> LLH {
        LLH::from_vector(self.v + other)
    }
}

impl Sub<&Vector3<f64>> for &LLH {
    type Output = LLH;

    fn sub(self, other: &Vector3<f64>) -> LLH {
        LLH::from_vector(self.v - other)
    }
}

impl AddAssign<Vector3<f64>> for LLH {
    fn add_assign(&mut self, other: Vector3<f64>) {
        self.v += other;
    }
}

impl SubAssign<Vector3<f64>> for LLH {
    fn sub_assign(&mut self, other: Vector3<f64>) {
        self.v -= other;
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Ecef {
    v: Vector3<f64>,
}

impl Ecef {
    pub fn new() -> Self {
        Self {
            v: Vector3::zeros(),
        }
    }

    pub fn from_coords(x: f64, y: f64, z: f64) -> Self {
        Self {
            v: Vector3::new(x, y, z),
        }
    }

    pub fn from_vector(vec: Vector3<f64>) -> Self {
        Self { v: vec }
    }

    pub fn x(&self) -> f64 {
        self.v.x
    }

    pub fn y(&self) -> f64 {
        self.v.y
    }

    pub fn z(&self) -> f64 {
        self.v.z
    }

    pub fn x_mut(&mut self) -> &mut f64 {
        &mut self.v.x
    }

    pub fn y_mut(&mut self) -> &mut f64 {
        &mut self.v.y
    }

    pub fn z_mut(&mut self) -> &mut f64 {
        &mut self.v.z
    }

    pub fn raw(&self) -> &Vector3<f64> {
        &self.v
    }
}

impl Sub<&Ecef> for &Ecef {
    type Output = Vector3<f64>;

    fn sub(self, other: &Ecef) -> Vector3<f64> {
        self.v - other.v
    }
}

impl Add<&Vector3<f64>> for &Ecef {
    type Output = Ecef;

    fn add(self, other: &Vector3<f64>) -> Ecef {
        Ecef::from_vector(self.v + other)
    }
}

impl Sub<&Vector3<f64>> for &Ecef {
    type Output = Ecef;

    fn sub(self, other: &Vector3<f64>) -> Ecef {
        Ecef::from_vector(self.v - other)
    }
}

impl AddAssign<Vector3<f64>> for Ecef {
    fn add_assign(&mut self, other: Vector3<f64>) {
        self.v += other;
    }
}

impl SubAssign<Vector3<f64>> for Ecef {
    fn sub_assign(&mut self, other: Vector3<f64>) {
        self.v -= other;
    }
}

#[derive(Debug, Clone, Copy)]
pub struct NED {
    v: Vector3<f64>,
}

impl NED {
    pub fn new() -> Self {
        Self {
            v: Vector3::zeros(),
        }
    }

    pub fn from_coords(north: f64, east: f64, down: f64) -> Self {
        Self {
            v: Vector3::new(north, east, down),
        }
    }

    pub fn from_vector(vec: Vector3<f64>) -> Self {
        Self { v: vec }
    }

    pub fn north(&self) -> f64 {
        self.v.x
    }

    pub fn east(&self) -> f64 {
        self.v.y
    }

    pub fn down(&self) -> f64 {
        self.v.z
    }

    pub fn north_mut(&mut self) -> &mut f64 {
        &mut self.v.x
    }

    pub fn east_mut(&mut self) -> &mut f64 {
        &mut self.v.y
    }

    pub fn down_mut(&mut self) -> &mut f64 {
        &mut self.v.z
    }

    pub fn raw(&self) -> &Vector3<f64> {
        &self.v
    }
}

impl Sub<&NED> for &NED {
    type Output = Vector3<f64>;

    fn sub(self, other: &NED) -> Vector3<f64> {
        self.v - other.v
    }
}

impl Add<&Vector3<f64>> for &NED {
    type Output = NED;

    fn add(self, other: &Vector3<f64>) -> NED {
        NED::from_vector(self.v + other)
    }
}

impl Sub<&Vector3<f64>> for &NED {
    type Output = NED;

    fn sub(self, other: &Vector3<f64>) -> NED {
        NED::from_vector(self.v - other)
    }
}

impl AddAssign<Vector3<f64>> for NED {
    fn add_assign(&mut self, other: Vector3<f64>) {
        self.v += other;
    }
}

impl SubAssign<Vector3<f64>> for NED {
    fn sub_assign(&mut self, other: Vector3<f64>) {
        self.v -= other;
    }
}

impl Default for LLH {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for Ecef {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for NED {
    fn default() -> Self {
        Self::new()
    }
}

impl Sub for LLH {
    type Output = Vector3<f64>;

    fn sub(self, other: LLH) -> Vector3<f64> {
        &self - &other
    }
}

impl Add<Vector3<f64>> for LLH {
    type Output = LLH;

    fn add(self, other: Vector3<f64>) -> LLH {
        &self + &other
    }
}

impl Sub<Vector3<f64>> for LLH {
    type Output = LLH;

    fn sub(self, other: Vector3<f64>) -> LLH {
        &self - &other
    }
}

impl Sub for Ecef {
    type Output = Vector3<f64>;

    fn sub(self, other: Ecef) -> Vector3<f64> {
        &self - &other
    }
}

impl Add<Vector3<f64>> for Ecef {
    type Output = Ecef;

    fn add(self, other: Vector3<f64>) -> Ecef {
        &self + &other
    }
}

impl Sub<Vector3<f64>> for Ecef {
    type Output = Ecef;

    fn sub(self, other: Vector3<f64>) -> Ecef {
        &self - &other
    }
}

impl Sub for NED {
    type Output = Vector3<f64>;

    fn sub(self, other: NED) -> Vector3<f64> {
        &self - &other
    }
}

impl Add<Vector3<f64>> for NED {
    type Output = NED;

    fn add(self, other: Vector3<f64>) -> NED {
        &self + &other
    }
}

impl Sub<Vector3<f64>> for NED {
    type Output = NED;

    fn sub(self, other: Vector3<f64>) -> NED {
        &self - &other
    }
}
