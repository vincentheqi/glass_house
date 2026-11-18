use glam::{Mat4, Vec3};
use std::fmt;

#[derive(Debug, Clone, Copy)]
pub struct Ray {
    origin : Vec3,
    direction : Vec3
}

impl Ray {
    pub fn new(origin: Vec3, direction: Vec3) -> Self {
        Ray { origin, direction }
    }

    pub fn origin(&self) -> Vec3 {
        self.origin
    }

    pub fn direction(&self) -> Vec3 {
        self.direction
    }

    pub fn at(&self, t: f32) -> Vec3 {
        self.origin + t * self.direction
    }

    pub fn transform(&self, m: Mat4) -> Ray {
        let new_origin = m.transform_point3(self.origin);
        let new_direction = m.transform_vector3(self.direction);
        Ray::new(new_origin, new_direction)
    }
}

impl fmt::Display for Ray {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Ray(origin={}, direction={})", self.origin(), self.direction())
    }
}




#[cfg(test)]
mod tests {
    //real tests
    use super::*;
    use glam::Mat4;

    
    fn approx_eq(a: Vec3, b: Vec3) -> bool {
        (a - b).length() < 1e-5
    }

    #[test]
    fn new_and_accessors_round_trip() {
        let origin = Vec3::new(1.0, 2.0, 3.0);
        let direction = Vec3::new(0.0, 0.0, 1.0);
        let ray = Ray::new(origin, direction);

        assert_eq!(ray.origin(), origin);
        assert_eq!(ray.direction(), direction);
    }

    #[test]
    fn at_zero_returns_origin() {
        let origin = Vec3::new(1.0, 2.0, 3.0);
        let direction = Vec3::new(4.0, 5.0, 6.0);
        let ray = Ray::new(origin, direction);

        assert_eq!(ray.at(0.0), origin);
    }

    #[test]
    fn at_arbitrary_t_matches_parametric_formula() {
        let origin = Vec3::new(0.0, 0.0, 0.0);
        let direction = Vec3::new(1.0, 2.0, 3.0);
        let ray = Ray::new(origin, direction);

        let result = ray.at(2.0);
        let expected = Vec3::new(2.0, 4.0, 6.0); // origin + 2 * direction

        assert_eq!(result, expected);
    }

    #[test]
    fn transform_translation_moves_origin_not_direction() {
        let ray = Ray::new(Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
        let m = Mat4::from_translation(Vec3::new(5.0, 0.0, 0.0));

        let transformed = ray.transform(m);

        assert_eq!(transformed.origin(), Vec3::new(6.0, 0.0, 0.0)); // moved
        assert_eq!(transformed.direction(), Vec3::new(0.0, 1.0, 0.0)); // unchanged
    }

    #[test]
    fn transform_rotation_rotates_both_origin_and_direction() {
        let ray = Ray::new(Vec3::new(1.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
        let m = Mat4::from_rotation_z(std::f32::consts::FRAC_PI_2); // 90 degrees

        let transformed = ray.transform(m);

        assert!(approx_eq(transformed.origin(), Vec3::new(0.0, 1.0, 0.0)));
        assert!(approx_eq(transformed.direction(), Vec3::new(0.0, 1.0, 0.0)));
    }

    #[test]
    fn display_format_contains_origin_and_direction() {
        let ray = Ray::new(Vec3::new(1.0, 2.0, 3.0), Vec3::new(0.0, 0.0, 1.0));
        let printed = format!("{}", ray);

        assert!(printed.contains("Ray"));
        assert!(printed.contains("origin"));
        assert!(printed.contains("direction"));
    }
}

