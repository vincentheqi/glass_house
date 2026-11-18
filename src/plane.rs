use crate::material::Material;
use crate::ray::Ray;
use crate::shape::{LocalHit, Shape};
use crate::transform::Transform;
use glam::{Quat, Vec2, Vec3};


pub struct Plane {
    pub transform: Transform,
    pub material: Material,
}

impl Plane {
    
    pub fn new(point: Vec3, normal: Vec3, material: Material) -> Self {
        
        let rotation = Quat::from_rotation_arc(Vec3::Y, normal.normalize());
        Plane {
            transform: Transform::from_parts(point, rotation, Vec3::ONE),
            material,
        }
    }

    pub fn with_transform(transform: Transform, material: Material) -> Self {
        Plane { transform, material }
    }
}

impl Shape for Plane {
    fn transform(&self) -> &Transform { &self.transform }
    fn material(&self) -> &Material { &self.material }

    
    fn local_hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<LocalHit> {
        let o = ray.origin();
        let d = ray.direction();

        if d.y.abs() < 1e-8 {
            return None; 
        }

        let t = -o.y / d.y;
        if t <= t_min || t >= t_max {
            return None;
        }
        Some(LocalHit { t, n: Vec3::Y, uv: Vec2::ZERO, front_face: d.y < 0.0 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f32 = 1e-4;
    fn approx(a: Vec3, b: Vec3) -> bool { (a - b).length() < EPS }
    fn grey() -> Material { Material::lambert(Vec3::splat(0.5)) }

    #[test]
    fn ground_plane_hit_from_above() {
        let plane = Plane::new(Vec3::new(0.0, -1.0, 0.0), Vec3::Y, grey());
        let ray = Ray::new(Vec3::new(0.0, 4.0, 0.0), Vec3::new(0.0, -1.0, 0.0));
        let hit = plane.hit(&ray, 0.0, f32::INFINITY).expect("should hit");
        assert!((hit.t - 5.0).abs() < EPS);
        assert!(approx(hit.p, Vec3::new(0.0, -1.0, 0.0)));
        assert!(approx(hit.n, Vec3::Y));
    }

    #[test]
    fn parallel_ray_misses() {
        let plane = Plane::new(Vec3::ZERO, Vec3::Y, grey());
        let ray = Ray::new(Vec3::new(0.0, 1.0, 0.0), Vec3::X);
        assert!(plane.hit(&ray, 0.0, f32::INFINITY).is_none());
    }

    #[test]
    fn plane_behind_ray_misses() {
        let plane = Plane::new(Vec3::ZERO, Vec3::Y, grey());
        let ray = Ray::new(Vec3::new(0.0, 1.0, 0.0), Vec3::Y); // pointing away
        assert!(plane.hit(&ray, 0.0, f32::INFINITY).is_none());
    }

    #[test]
    fn tilted_wall_facing_plus_z() {
        // a wall at z = -3 facing the camera
        let wall = Plane::new(Vec3::new(0.0, 0.0, -3.0), Vec3::Z, grey());
        let ray = Ray::new(Vec3::new(1.0, 2.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let hit = wall.hit(&ray, 0.0, f32::INFINITY).expect("should hit");
        assert!(approx(hit.p, Vec3::new(1.0, 2.0, -3.0)));
        assert!(approx(hit.n, Vec3::Z));
    }
}
