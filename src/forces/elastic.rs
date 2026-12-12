use crate::forces::newton::Force;
use crate::forces::requirements::ForceProperties;
use crate::vectors::vectors::Vector3D;
#[derive(Copy, Clone, Debug)]
struct ElasticForce {
    force: Force,
    stiffness: f64,
    position: Vector3D,
}
impl ElasticForce {
    // pub fn set(
    //     self,
    //     first_known: KnownInElasticForce,
    //     second_known: KnownInElasticForce,
    //     third_known: Option<KnownInElasticForce>,
    // ) -> Self {
    //     match (first_known, second_known, third_known) {
    //         (
    //             KnownInElasticForce::Stiffness(stiffness),
    //             KnownInElasticForce::Position(position),
    //             None,
    //         ) => {
    //             let mut elasticforce = Self {
    //                 stiffness,
    //                 position,
    //                 ..self
    //             };
    //             elasticforce.force.value = elasticforce.calculate_value();
    //             elasticforce
    //         }
    //         (KnownInForce::Mass(mass), KnownInForce::Value(value)) => {
    //             let mut force = Self {
    //                 mass,
    //                 value,
    //                 ..self
    //             };
    //             force.acceleration = force.calculate_acceleration();
    //             force
    //         }
    //         (KnownInForce::Acceleration(acceleration), KnownInForce::Value(value)) => {
    //             let mut force = Self {
    //                 acceleration,
    //                 value,
    //                 ..self
    //             };
    //             force.mass = force.calculate_mass();
    //             force
    //         }
    //         _ => {
    //             dbg!("Arguments doesn't match criteria!");
    //             Self { ..self }
    //         }
    //     }
    // }

    fn calculate_value(&self) -> Vector3D {
        self.position.return_self().scale(self.stiffness)
    }
}
// impl ForceProperties for ElasticForce {
//     /// Method creates new ElasticForce with default values.
//     fn new() -> Self {
//         Self {
//             force: Force::default(),
//             stiffness: 0.0,
//             position: Vector3D::default(),
//         }
//     }
//     /// Method returns ElasticForce without consuming it.
//     fn return_self(&self) -> Self {
//         Self {
//             force: self.force,
//             stiffness: self.stiffness,
//             position: self.position,
//         }
//     }
//     /// Method returns ElasticForce's acceleration.
//     fn get_acceleration(&self) -> Vector3D {
//         self.force.acceleration
//     }
//     /// Method returns Force's value.
//     fn get_value(&self) -> Vector3D {
//         self.force.value
//     }
// }
