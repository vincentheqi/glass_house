use crate::material::Material;
use crate::ray::Ray;
use crate::shape::{LocalHit, Shape};
use crate::transform::Transform;
use glam::{Vec2, Vec3};
use std::f32::consts::PI;


pub struct Sphere {
    pub transform: Transform,
    pub material: Material,
}

impl Sphere {

    pub fn new(center: Vec3, radius: f32, material: Material) -> Self {
        Sphere {
            transform: Transform::new(center, Vec3::ZERO, Vec3::splat(radius)),
            material,
        }
    }


    pub fn with_transform(transform: Transform, material: Material) -> Self {
        Sphere { transform, material }
    }
}

impl Shape for Sphere {
    fn transform(&self) -> &Transform { &self.transform }
    fn material(&self) -> &Material { &self.material }


    fn local_hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<LocalHit> {
        let o = ray.origin();
        let d = ray.direction();

        let a = d.dot(d);
        let b = 2.0 * d.dot(o);
        let c = o.dot(o) - 1.0;

        let discriminant = b * b - 4.0 * a * c;
        if discriminant < 0.0 {
            return None;
        }

        let sqrt_disc = discriminant.sqrt();
        let t_near = (-b - sqrt_disc) / (2.0 * a);
        let t_far = (-b + sqrt_disc) / (2.0 * a);

        let t = if t_near > t_min && t_near < t_max {
            t_near
        } else if t_far > t_min && t_far < t_max {
            t_far
        } else {
            return None;
        };


        let p = ray.at(t); 
        Some(LocalHit { t, n: p, uv: sphere_uv(p), front_face: d.dot(p) < 0.0 })
    }
}



pub fn sphere_uv(p: Vec3) -> Vec2 {
    let alpha = p.x.atan2(p.z);
    let theta = p.y.clamp(-1.0, 1.0).acos();
    Vec2::new(0.5 + alpha / (2.0 * PI), theta / PI)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f32 = 1e-4;
    fn approx(a: Vec3, b: Vec3) -> bool { (a - b).length() < EPS }
    fn red() -> Material { Material::lambert(Vec3::new(1.0, 0.0, 0.0)) }

    #[test]
    fn hit_from_front() {
        let s = Sphere::new(Vec3::ZERO, 1.0, red());
        let ray = Ray::new(Vec3::new(0.0, 0.0, 5.0), Vec3::new(0.0, 0.0, -1.0));
        let hit = s.hit(&ray, 0.0, f32::INFINITY).expect("should hit");
        assert!((hit.t - 4.0).abs() < EPS);
        assert!(approx(hit.p, Vec3::new(0.0, 0.0, 1.0)));
        assert!(approx(hit.n, Vec3::Z));
    }

    #[test]
    fn uv_at_key_points() {
        let close = |a: Vec2, b: Vec2| (a - b).length() < EPS;
        assert!(close(sphere_uv(Vec3::Z), Vec2::new(0.5, 0.5)));   // facing camera: image centre
        assert!(close(sphere_uv(Vec3::X), Vec2::new(0.75, 0.5)));  // viewer's right: east of centre
        assert!(close(sphere_uv(-Vec3::X), Vec2::new(0.25, 0.5))); // viewer's left: west of centre
        assert!(sphere_uv(Vec3::Y).y.abs() < EPS);                 // north pole: top row
        assert!((sphere_uv(-Vec3::Y).y - 1.0).abs() < EPS);        // south pole: bottom row
    }

    #[test]
    fn uv_follows_the_transform() {
       
        let s = Sphere::new(Vec3::new(3.0, 1.0, -2.0), 2.0, red());
        let ray = Ray::new(Vec3::new(3.0, 1.0, 10.0), Vec3::new(0.0, 0.0, -1.0));
        let hit = s.hit(&ray, 0.0, f32::INFINITY).unwrap();
        assert!((hit.uv - Vec2::new(0.5, 0.5)).length() < EPS);
    }

    #[test]
    fn hit_from_outside_is_front_face() {
        let s = Sphere::new(Vec3::ZERO, 1.0, red());
        let ray = Ray::new(Vec3::new(0.0, 0.0, 5.0), Vec3::new(0.0, 0.0, -1.0));
        assert!(s.hit(&ray, 0.0, f32::INFINITY).unwrap().front_face);
    }

    #[test]
    fn hit_from_inside_flips_normal_toward_ray() {
        // a ray inside a glass ball leaving through the far side
        let s = Sphere::new(Vec3::ZERO, 2.0, red());
        let ray = Ray::new(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0));
        let hit = s.hit(&ray, 1e-3, f32::INFINITY).expect("should hit the far side");
        assert!(!hit.front_face);
        assert!(approx(hit.p, Vec3::new(0.0, 0.0, -2.0)));
        assert!(approx(hit.n, Vec3::Z)); // points back at the ray, into the ball
    }

    #[test]
    fn miss() {
        let s = Sphere::new(Vec3::ZERO, 1.0, red());
        let ray = Ray::new(Vec3::new(0.0, 2.0, 5.0), Vec3::new(0.0, 0.0, -1.0));
        assert!(s.hit(&ray, 0.0, f32::INFINITY).is_none());
    }

    #[test]
    fn translated_and_scaled_sphere_matches_old_math() {
        
        let s = Sphere::new(Vec3::new(2.0, 3.0, -4.0), 2.0, red());
        let ray = Ray::new(Vec3::new(2.0, 3.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let hit = s.hit(&ray, 0.0, f32::INFINITY).expect("should hit");
        assert!((hit.t - 2.0).abs() < EPS);
        assert!(approx(hit.p, Vec3::new(2.0, 3.0, -2.0)));
        assert!(approx(hit.n, Vec3::Z));
    }

    #[test]
    fn t_max_rejects_far_hits() {
        let s = Sphere::new(Vec3::ZERO, 1.0, red());
        let ray = Ray::new(Vec3::new(0.0, 0.0, 5.0), Vec3::new(0.0, 0.0, -1.0));
        assert!(s.hit(&ray, 0.0, 3.0).is_none());
    }

    #[test]
    fn ellipsoid_from_nonuniform_scale() {
        
        let xf = Transform::new(Vec3::ZERO, Vec3::ZERO, Vec3::new(3.0, 1.0, 1.0));
        let s = Sphere::with_transform(xf, red());
        let ray = Ray::new(Vec3::new(10.0, 0.0, 0.0), Vec3::new(-1.0, 0.0, 0.0));
        let hit = s.hit(&ray, 0.0, f32::INFINITY).expect("should hit");
        assert!(approx(hit.p, Vec3::new(3.0, 0.0, 0.0)));
        assert!(approx(hit.n, Vec3::X));
    }
}
