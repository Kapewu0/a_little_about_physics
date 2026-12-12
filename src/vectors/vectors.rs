#[derive(Debug, Clone, Copy)]
pub struct Vector3D {
    x: f64,
    y: f64,
    z: f64,
}
impl Default for Vector3D {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
    }
}
impl Vector3D {
    /// Method creates new Vector3D using given coordinates (x, y, z).
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }
    /// Method returns Vector3D without consuming it.
    pub fn return_self(&self) -> Self {
        Self {
            x: self.x,
            y: self.y,
            z: self.z,
        }
    }
    /// TODO!
    pub fn change_cords_to_polar3d(&mut self, x: f64, y: f64, z: f64) {
        todo!()
    }
    /// Method returns magnitude of Vector3D as f64.
    pub fn magnitude(self) -> f64 {
        (self.x.powi(2) + self.y.powi(2) + self.z.powi(2)).sqrt()
    }
    /// Method scales every Vector3D's component by given factor of type f64.
    pub fn scale(&mut self, factor: f64) -> Self {
        Vector3D::new(self.x * factor, self.y * factor, self.z * factor)
    }
    /// Method adds to Vector3D another Vector3D without consuming it.
    pub fn add_vector(&mut self, second_vector: &Vector3D) {
        self.x += second_vector.x;
        self.y += second_vector.y;
        self.z += second_vector.z;
    }
    /// Method returns dot product of two Vector3Ds as f64.
    pub fn dot(self, second_vector: &Vector3D) -> f64 {
        self.x * second_vector.x + self.y * second_vector.y + self.z * second_vector.z
    }
    /// Method returns cross product of two Vector3Ds as Vector3D.
    pub fn cross(self, second_vector: &Vector3D) -> Vector3D {
        Self {
            x: self.y * second_vector.z - self.z * second_vector.y,
            y: self.z * second_vector.x - self.x * second_vector.z,
            z: self.x * second_vector.y - self.y * second_vector.x,
        }
    }
}
