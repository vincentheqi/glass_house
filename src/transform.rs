use glam::{EulerRot, Mat3, Mat4, Quat, Vec3};


#[derive(Debug, Clone, Copy)]
pub struct Transform {
    translation: Vec3,
    rotation: Quat,
    scale: Vec3,
    matrix: Mat4,
    inverse: Mat4,
    normal_matrix: Mat3,
}

impl Transform {
   
    pub fn new(translation: Vec3, rotation_deg: Vec3, scale: Vec3) -> Self {
        let rotation = Quat::from_euler(
            EulerRot::XYZ,
            rotation_deg.x.to_radians(),
            rotation_deg.y.to_radians(),
            rotation_deg.z.to_radians(),
        );
        Self::from_parts(translation, rotation, scale)
    }

   
    pub fn from_parts(translation: Vec3, rotation: Quat, scale: Vec3) -> Self {
       
        let matrix = Mat4::from_scale_rotation_translation(scale, rotation, translation);
        let inverse = matrix.inverse();
        let normal_matrix = Mat3::from_mat4(inverse).transpose();
        Transform { translation, rotation, scale, matrix, inverse, normal_matrix }
    }

   
    pub fn identity() -> Self {
        Self::from_parts(Vec3::ZERO, Quat::IDENTITY, Vec3::ONE)
    }

    pub fn translation(&self) -> Vec3 { self.translation }
    pub fn rotation(&self) -> Quat { self.rotation }
    pub fn scale(&self) -> Vec3 { self.scale }
    pub fn matrix(&self) -> Mat4 { self.matrix }
    pub fn inverse(&self) -> Mat4 { self.inverse }

   
    pub fn normal_to_world(&self, n: Vec3) -> Vec3 {
        (self.normal_matrix * n).normalize()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: Vec3, b: Vec3) -> bool { (a - b).length() < 1e-5 }

    #[test]
    fn identity_changes_nothing() {
        let t = Transform::identity();
        let p = Vec3::new(1.0, 2.0, 3.0);
        assert!(approx(t.matrix().transform_point3(p), p));
    }

    #[test]
    fn inverse_undoes_matrix() {
        let t = Transform::new(Vec3::new(1.0, -2.0, 3.0), Vec3::new(30.0, 45.0, 10.0), Vec3::new(2.0, 1.0, 0.5));
        let p = Vec3::new(0.3, 0.7, -1.1);
        let back = t.inverse().transform_point3(t.matrix().transform_point3(p));
        assert!(approx(back, p));
    }

    #[test]
    fn scale_happens_before_translate() {
        
        let t = Transform::new(Vec3::new(10.0, 0.0, 0.0), Vec3::ZERO, Vec3::splat(2.0));
        assert!(approx(t.matrix().transform_point3(Vec3::X), Vec3::new(12.0, 0.0, 0.0)));
    }

    #[test]
    fn normals_stay_perpendicular_under_nonuniform_scale() {
      
        let t = Transform::new(Vec3::ZERO, Vec3::ZERO, Vec3::new(1.0, 0.5, 1.0));
        let tangent = Vec3::new(1.0, -1.0, 0.0);                
        let normal = Vec3::new(1.0, 1.0, 0.0).normalize();      
        let world_tangent = t.matrix().transform_vector3(tangent);
        let world_normal = t.normal_to_world(normal);
        assert!(world_tangent.dot(world_normal).abs() < 1e-5);
        assert!((world_normal.length() - 1.0).abs() < 1e-5);
    }
}
