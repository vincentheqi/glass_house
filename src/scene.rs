use crate::film::Color;
use crate::light::Light;
use crate::ray::Ray;
use crate::shape::{Hit, Shape};
use glam::Vec3;


pub const EPSILON: f32 = 1e-3;


pub struct Scene {
    
    pub shapes: Vec<Box<dyn Shape>>,
    pub lights: Vec<Light>,
    pub ambient: Color,    // Ia in  ka · Ia
    pub background: Color,
    /// Reproduces an old bug for the poster's bug-and-fix image: treat every glass hit
    /// as "entering", so η is never inverted when a ray leaves the glass. Keep false.
    pub every_hit_enters: bool,
    /// Optional sky gradient (horizon color, zenith color) used instead of `background`
    /// for rays that miss everything. Glass shows mostly what it reflects, so this matters.
    pub sky: Option<(Color, Color)>,
}

impl Scene {
    pub fn new(background: Color, ambient: Color) -> Self {
        Scene { shapes: Vec::new(), lights: Vec::new(), ambient, background, every_hit_enters: false, sky: None }
    }

    
    pub fn add(&mut self, shape: impl Shape + 'static) {
        self.shapes.push(Box::new(shape));
    }

    /// The color seen along a ray that hits nothing: a vertical blend from the
    /// horizon color to the zenith color by the ray's height, or the flat background.
    pub fn background_color(&self, direction: Vec3) -> Color {
        match self.sky {
            Some((horizon, zenith)) => {
                let up = direction.normalize().y.clamp(0.0, 1.0).sqrt(); // more blue sooner
                horizon * (1.0 - up) + zenith * up
            }
            None => self.background,
        }
    }

    pub fn add_light(&mut self, light: Light) {
        self.lights.push(light);
    }

   
    pub fn nearest_hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Hit> {
        let mut closest = t_max;
        let mut result = None;
        for shape in &self.shapes {
            if let Some(hit) = shape.hit(ray, t_min, closest) {
                closest = hit.t;
                result = Some(hit);
            }
        }
        result
    }

    
    pub fn in_shadow(&self, p: Vec3, light: &Light) -> bool {
        let to_light = light.position - p;
        let distance = to_light.length();
        let shadow_ray = Ray::new(p, to_light / distance);
        
        // Simplification (as in Whitted 1980): transparent objects do not block light,
        // so sunlight still reaches the inside of a glass room.
        self.shapes
            .iter()
            .filter(|shape| shape.material().kt == 0.0)
            .any(|shape| shape.hit(&shadow_ray, EPSILON, distance).is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Material;
    use crate::plane::Plane;
    use crate::sphere::Sphere;

    fn mat(c: Color) -> Material { Material::lambert(c) }

    #[test]
    fn nearest_shape_wins_regardless_of_list_order() {
        let red = Color::new(1.0, 0.0, 0.0);
        let blue = Color::new(0.0, 0.0, 1.0);
        let mut scene = Scene::new(Color::ZERO, Color::ZERO);
        scene.add(Sphere::new(Vec3::new(0.0, 0.0, -3.0), 1.0, mat(red)));  // near
        scene.add(Sphere::new(Vec3::new(0.0, 0.0, -8.0), 1.0, mat(blue))); // far, listed last
        let ray = Ray::new(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0));
        let hit = scene.nearest_hit(&ray, 0.0, f32::INFINITY).expect("should hit");
        assert_eq!(hit.material.diffuse, red);
        assert!((hit.t - 2.0).abs() < 1e-4);
    }

    #[test]
    fn sphere_in_front_of_plane_wins() {
        let mut scene = Scene::new(Color::ZERO, Color::ZERO);
        scene.add(Plane::new(Vec3::new(0.0, 0.0, -10.0), Vec3::Z, mat(Color::ONE)));
        scene.add(Sphere::new(Vec3::new(0.0, 0.0, -3.0), 1.0, mat(Color::X)));
        let ray = Ray::new(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0));
        let hit = scene.nearest_hit(&ray, 0.0, f32::INFINITY).unwrap();
        assert!((hit.t - 2.0).abs() < 1e-4);
    }

    #[test]
    fn point_under_sphere_is_shadowed() {
        let mut scene = Scene::new(Color::ZERO, Color::ZERO);
        scene.add(Plane::new(Vec3::ZERO, Vec3::Y, mat(Color::ONE)));
        scene.add(Sphere::new(Vec3::new(0.0, 2.0, 0.0), 1.0, mat(Color::ONE)));
        let light = Light::new(Vec3::new(0.0, 10.0, 0.0), Color::ONE);
        assert!(scene.in_shadow(Vec3::ZERO, &light));                    // directly below
        assert!(!scene.in_shadow(Vec3::new(5.0, 0.0, 0.0), &light));     // off to the side
    }

    #[test]
    fn object_beyond_the_light_casts_no_shadow() {
        let mut scene = Scene::new(Color::ZERO, Color::ZERO);
        scene.add(Sphere::new(Vec3::new(0.0, 20.0, 0.0), 1.0, mat(Color::ONE))); // above the light
        let light = Light::new(Vec3::new(0.0, 10.0, 0.0), Color::ONE);
        assert!(!scene.in_shadow(Vec3::ZERO, &light));
    }

    #[test]
    fn sky_gradient_goes_from_horizon_to_zenith() {
        let mut scene = Scene::new(Color::ZERO, Color::ZERO);
        assert_eq!(scene.background_color(Vec3::Y), Color::ZERO); // no sky: flat background
        let (horizon, zenith) = (Color::new(1.0, 0.9, 0.8), Color::new(0.2, 0.4, 0.9));
        scene.sky = Some((horizon, zenith));
        assert!((scene.background_color(Vec3::X) - horizon).length() < 1e-5);
        assert!((scene.background_color(Vec3::Y * 3.0) - zenith).length() < 1e-5);
        assert!((scene.background_color(-Vec3::Y) - horizon).length() < 1e-5); // below: horizon
    }

    #[test]
    fn glass_does_not_block_light() {
        let mut scene = Scene::new(Color::ZERO, Color::ZERO);
        scene.add(Sphere::new(Vec3::new(0.0, 2.0, 0.0), 1.0, Material::glass(1.5)));
        let light = Light::new(Vec3::new(0.0, 10.0, 0.0), Color::ONE);
        assert!(!scene.in_shadow(Vec3::ZERO, &light));
    }

    #[test]
    fn surface_does_not_shadow_itself() {
        // top of a sphere, light straight above: the shadow ray starts ON the sphere
        let mut scene = Scene::new(Color::ZERO, Color::ZERO);
        scene.add(Sphere::new(Vec3::ZERO, 1.0, mat(Color::ONE)));
        let light = Light::new(Vec3::new(0.0, 10.0, 0.0), Color::ONE);
        assert!(!scene.in_shadow(Vec3::new(0.0, 1.0, 0.0), &light));
    }
}
