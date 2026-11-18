use crate::ray::Ray;
use glam::Vec3;

pub struct Camera {
    origin: Vec3,
    u: Vec3,
    v: Vec3,
    w: Vec3,
    lower_left: Vec3,
    horizontal: Vec3,
    vertical: Vec3,
}

impl Camera {
    pub fn new(eye: Vec3, target: Vec3, up: Vec3, vfov_deg: f32, aspect: f32) -> Self {
        let w = (eye - target).normalize();
        let u = up.cross(w).normalize();
        let v = w.cross(u);

        let theta = vfov_deg.to_radians();
        let height = 2.0 * (theta / 2.0).tan();
        let width = aspect * height;

        let horizontal = width * u;
        let vertical = height * v;
        let lower_left = eye - horizontal / 2.0 - vertical / 2.0 - w;

        Camera {origin: eye, u, v, w, lower_left, horizontal, vertical}

    }

    pub fn ray(&self, s: f32, t: f32) -> Ray {
        let point_on_plane = self.lower_left + s * self.horizontal + t * self.vertical;
        Ray::new(self.origin, point_on_plane - self.origin)
    }

    pub fn u(&self) -> Vec3 {self.u}
    pub fn v(&self) -> Vec3 {self.v}
    pub fn w(&self) -> Vec3 {self.w}
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f32 = 1e-5;

    fn approx(a: Vec3, b: Vec3) -> bool {
        (a - b).length() < EPS
    }


    fn simple_camera() -> Camera {
        Camera::new(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0), Vec3::Y, 90.0, 1.0)
    }

    #[test]
    fn basis_is_orthonormal() {
        let cam = Camera::new(Vec3::new(3.0, 2.0, 5.0), Vec3::ZERO, Vec3::Y, 60.0, 4.0 / 3.0);
        // unit length
        assert!((cam.u().length() - 1.0).abs() < EPS);
        assert!((cam.v().length() - 1.0).abs() < EPS);
        assert!((cam.w().length() - 1.0).abs() < EPS);
        // mutually perpendicular
        assert!(cam.u().dot(cam.v()).abs() < EPS);
        assert!(cam.v().dot(cam.w()).abs() < EPS);
        assert!(cam.w().dot(cam.u()).abs() < EPS);
    }

    #[test]
    fn basis_for_simple_camera() {
        let cam = simple_camera();
        assert!(approx(cam.u(), Vec3::X));   // right  = +x
        assert!(approx(cam.v(), Vec3::Y));   // up     = +y
        assert!(approx(cam.w(), Vec3::Z));   // back   = +z
    }

    #[test]
    fn center_ray_points_at_target() {
        let cam = simple_camera();
        let r = cam.ray(0.5, 0.5);
        assert!(approx(r.origin(), Vec3::ZERO));
        assert!(approx(r.direction().normalize(), Vec3::new(0.0, 0.0, -1.0)));
    }

    #[test]
    fn corner_rays() {
        let cam = simple_camera();
        assert!(approx(cam.ray(0.0, 0.0).direction(), Vec3::new(-1.0, -1.0, -1.0))); // bottom-left
        assert!(approx(cam.ray(1.0, 0.0).direction(), Vec3::new( 1.0, -1.0, -1.0))); // bottom-right
        assert!(approx(cam.ray(0.0, 1.0).direction(), Vec3::new(-1.0,  1.0, -1.0))); // top-left
        assert!(approx(cam.ray(1.0, 1.0).direction(), Vec3::new( 1.0,  1.0, -1.0))); // top-right
    }

    #[test]
    fn aspect_ratio_widens_view_plane() {
        // aspect 2: height 2, width 4, so the right edge is at x = 2
        let cam = Camera::new(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0), Vec3::Y, 90.0, 2.0);
        assert!(approx(cam.ray(1.0, 0.5).direction(), Vec3::new(2.0, 0.0, -1.0)));
    }

    #[test]
    fn moved_camera_still_aims_at_target() {
        let eye = Vec3::new(4.0, 3.0, 5.0);
        let target = Vec3::new(1.0, 0.0, -2.0);
        let cam = Camera::new(eye, target, Vec3::Y, 45.0, 4.0 / 3.0);
        let r = cam.ray(0.5, 0.5);
        assert!(approx(r.direction().normalize(), (target - eye).normalize()));
    }
}