use crate::forces::newton::Force;
use crate::forces::requirements::ForceProperties;
use crate::vectors::vectors::Vector3D;
const GRAVITATIONAL: f64 = 6.67430e-11;
#[derive(Copy, Clone, Debug, Default)]
pub struct CoulombForce {
    force: Force,
    stiffness: f64,
    position: Vector3D,
}
