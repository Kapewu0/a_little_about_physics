use crate::vectors::vectors::Vector3D;
/// Necessities required to define force
pub trait ForceProperties {
    /// Method creates new Force with default values.
    fn new() -> Self;
    /// Method returns Force without consuming it.
    fn return_self(&self) -> Self;
    /// Method returns Force's acceleration.
    fn get_acceleration(&self) -> Vector3D;
    /// Method returns Force's value
    fn get_value(&self) -> Vector3D;
}
/// Possible forces that can be applied to objects or be calculated using formulas.
pub enum ForceType {
    Force,
    ElasticForce,
    GravitationalForce,
    ElectrostaticForce,
}
pub enum KnownInForce {
    Mass(f64),
    Acceleration(Vector3D),
    Value(Vector3D),
}

impl KnownInForce {
    pub fn as_mass(&self) -> Option<f64> {
        match self {
            KnownInForce::Mass(m) => Some(*m),
            _ => None,
        }
    }
    pub fn as_acceleration(&self) -> Option<Vector3D> {
        match self {
            KnownInForce::Acceleration(a) => Some(*a),
            _ => None,
        }
    }
    pub fn as_value(&self) -> Option<Vector3D> {
        match self {
            KnownInForce::Value(v) => Some(*v),
            _ => None,
        }
    }
}

pub enum KnownInElasticForce {
    Force(KnownInForce),
    Stiffness(f64),
    Position(Vector3D),
}
