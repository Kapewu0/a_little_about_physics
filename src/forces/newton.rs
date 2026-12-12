use crate::forces::requirements::{ForceProperties, KnownInForce};
use crate::vectors::vectors::Vector3D;

#[derive(Copy, Clone, Debug, Default)]
pub struct Force {
    mass: f64,
    acceleration: Vector3D,
    value: Vector3D,
}

impl Force {
    /// Method sets Force components accordingly to given arguments
    pub fn set(self, first_known: KnownInForce, second_known: KnownInForce) -> Self {
        let mass: Option<f64> = first_known.as_mass().or(second_known.as_mass());
        let acceleration: Option<Vector3D> = first_known
            .as_acceleration()
            .or(second_known.as_acceleration());
        let value: Option<Vector3D> = second_known.as_value().or(first_known.as_value());
        match (mass, acceleration, value) {
            (Some(mass), Some(acceleration), None) => {
                let mut force = Self {
                    mass,
                    acceleration,
                    ..self
                };
                force.value = force.calculate_value();
                return force;
            }
            _ => {}
        }
        self
    }

    /// Method calculates Force's mass and returns it.
    fn calculate_mass(&mut self) -> f64 {
        self.acceleration.magnitude() / self.acceleration.magnitude()
    }
    /// Method calculates Force's acceleration and returns it.
    fn calculate_acceleration(&mut self) -> Vector3D {
        self.value.return_self().scale(1.0 / self.mass)
    }
    /// Method calculates Force's value and returns it.
    fn calculate_value(&self) -> Vector3D {
        self.acceleration.return_self().scale(self.mass)
    }
}
impl ForceProperties for Force {
    /// Method creates new Force with default values.
    fn new() -> Self {
        Self {
            mass: 0.0,
            acceleration: Vector3D::default(),
            value: Vector3D::default(),
        }
    }
    /// Method returns Force without consuming it.
    fn return_self(&self) -> Self {
        Self {
            mass: self.mass,
            acceleration: self.acceleration,
            value: self.value,
        }
    }
    /// Method returns Force's acceleration.
    fn get_acceleration(&self) -> Vector3D {
        self.acceleration
    }
    /// Method returns Force's value.
    fn get_value(&self) -> Vector3D {
        self.value
    }
}
