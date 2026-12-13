use crate::film::Color;
use crate::optics::{reflect, refract, schlick};
use crate::ray::Ray;
use crate::render::trace;
use crate::scene::Scene;
use crate::shape::Hit;
use crate::noise::fractal;
use crate::texture::Texture;
use glam::Vec2;


#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Material {
    pub diffuse: Color,
    pub specular: Color,
    pub shininess: f32,
    pub texture: Option<&'static Texture>, 
    pub emissive: Color, 
    pub km: f32,  // mirror reflection weight (Lecture 9)
    pub kt: f32,  // transmission weight: 0 = opaque, 1 = clear glass (Lecture 10)
    pub ior: f32, // index of refraction, used when kt > 0
    pub variation: f32, // strength of large Perlin-noise color patches on a texture (0 = none)
}

impl Material {
    pub fn new(diffuse: Color, specular: Color, shininess: f32) -> Self {
        Material {
            diffuse, specular, shininess,
            texture: None, emissive: Color::ZERO,
            km: 0.0, kt: 0.0, ior: 1.0, variation: 0.0,
        }
    }

    /// Clear glass: no diffuse color, a sharp highlight from the lights, and all the
    /// rest comes from the reflected and refracted rays, mixed by Fresnel.
    pub fn glass(ior: f32) -> Self {
        Material { kt: 1.0, ior, ..Material::new(Color::ZERO, Color::ONE, 300.0) }
    }

    /// Adds a mirror reflection on top of any material: color += km · color(reflected ray).
    pub fn with_reflection(self, km: f32) -> Self {
        Material { km, ..self }
    }

    
    pub fn lambert(diffuse: Color) -> Self {
        Material::new(diffuse, Color::ZERO, 1.0)
    }

    pub fn blinn_phong(diffuse: Color, specular: Color, shininess: f32) -> Self {
        Material::new(diffuse, specular, shininess)
    }

    
    pub fn textured(texture: &'static Texture, specular: Color, shininess: f32) -> Self {
        Material { texture: Some(texture), ..Material::new(Color::ONE, specular, shininess) }
    }

   
    pub fn emissive(color: Color) -> Self {
        Material { emissive: color, ..Material::new(Color::ZERO, Color::ZERO, 1.0) }
    }

    
    /// Breaks up a repeating texture with large, soft patches: where the noise is high
    /// the color is lighter and yellower, where it is low darker and greener.
    pub fn with_variation(self, variation: f32) -> Self {
        Material { variation, ..self }
    }

    pub fn diffuse_at(&self, uv: Vec2) -> Color {
        let base = match self.texture {
            Some(texture) => self.diffuse * texture.sample(uv),
            None => self.diffuse,
        };
        if self.variation == 0.0 {
            return base;
        }
        // Patches about 12 texture repeats across, with finer detail from 4 octaves.
        let n = self.variation * fractal(uv * 0.08, 4);
        base * Color::new(1.0 + 1.0 * n, 1.0 + 0.7 * n, 1.0 + 0.3 * n)
    }
}


pub fn shade_pixel(scene: &Scene, ray: &Ray, hit: &Hit) -> Color {
    let m = &hit.material;
    let n = hit.n;                                   
    let v = -ray.direction().normalize();            

    if m.emissive != Color::ZERO {
        return m.emissive; 
    }

    let kd = m.diffuse_at(hit.uv); 

    let mut color = kd * scene.ambient;

    for light in &scene.lights {
        let l = (light.position - hit.p).normalize(); 

        let n_dot_l = n.dot(l);
        if n_dot_l <= 0.0 {
            continue; 
        }
        if scene.in_shadow(hit.p + hit.n * 0.005, light) {
            continue; 
        }

        
        color += kd * light.intensity * n_dot_l;

        
        let h = (v + l).normalize();
        let n_dot_h = n.dot(h).max(0.0);
        color += m.specular * light.intensity * n_dot_h.powf(m.shininess);
    }

    color 
}


/// The recursive part of color(ray, depth) (Lectures 9 and 10).
/// Local shading first, then mirror reflection (km) and glass (kt).
pub fn shade(scene: &Scene, ray: &Ray, hit: &Hit, depth: u32) -> Color {
    let m = &hit.material;
    let mut color = shade_pixel(scene, ray, hit);
    if depth == 0 || (m.km == 0.0 && m.kt == 0.0) {
        return color;
    }

    let d = ray.direction().normalize();
    let n = hit.n; // already faces the incoming ray
    // New rays start at the hit point; the t_min = EPSILON in nearest_hit moves them
    // off the surface along their own direction, which works for both sides.
    let reflected = trace(scene, &Ray::new(hit.p, reflect(d, n)), depth - 1);

    if m.km > 0.0 {
        color += m.km * reflected;
    }

    if m.kt > 0.0 {
        // entering glass: η = 1/ior; leaving glass: η = ior
        let entering = hit.front_face || scene.every_hit_enters;
        let eta = if entering { 1.0 / m.ior } else { m.ior };
        match refract(d, n, eta) {
            Some(t) => {
                // Schlick uses the angle on the air side: the incoming ray when
                // entering, the refracted ray when leaving
                let cos_air = if entering { -d.dot(n) } else { -t.dot(n) };
                let r = schlick(cos_air, m.ior);
                let transmitted = trace(scene, &Ray::new(hit.p, t), depth - 1);
                color += m.kt * (r * reflected + (1.0 - r) * transmitted);
            }
            // total internal reflection: everything is reflected
            None => color += m.kt * reflected,
        }
    }
    color
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::light::Light;
    use crate::plane::Plane;
    use crate::sphere::Sphere;
    use glam::Vec3;

    const EPS: f32 = 1e-4;

    
    fn floor_scene(material: Material) -> Scene {
        let mut scene = Scene::new(Color::ZERO, Color::ZERO);
        scene.add(Plane::new(Vec3::ZERO, Vec3::Y, material));
        scene.add_light(Light::new(Vec3::new(0.0, 10.0, 0.0), Color::ONE));
        scene
    }

    fn shade_straight_down(scene: &Scene, x: f32) -> Color {
        let ray = Ray::new(Vec3::new(x, 5.0, 0.0), Vec3::new(0.0, -1.0, 0.0));
        let hit = scene.nearest_hit(&ray, EPS, f32::INFINITY).expect("should hit floor");
        shade_pixel(scene, &ray, &hit)
    }

    #[test]
    fn lambert_head_on_is_full_diffuse() {
        
        let scene = floor_scene(Material::lambert(Color::new(0.5, 0.25, 1.0)));
        let c = shade_straight_down(&scene, 0.0);
        assert!((c - Color::new(0.5, 0.25, 1.0)).length() < EPS);
    }

    #[test]
    fn lambert_falls_off_with_cosine() {
        
        let scene = floor_scene(Material::lambert(Color::ONE));
        let c = shade_straight_down(&scene, 10.0);
        assert!((c.x - std::f32::consts::FRAC_1_SQRT_2).abs() < EPS);
    }

    #[test]
    fn specular_adds_highlight_when_h_equals_n() {
        
        let scene = floor_scene(Material::blinn_phong(Color::splat(0.5), Color::splat(0.3), 50.0));
        let c = shade_straight_down(&scene, 0.0);
        assert!((c.x - 0.8).abs() < EPS);
    }

    #[test]
    fn shadowed_point_gets_only_ambient() {
        let mut scene = floor_scene(Material::lambert(Color::ONE));
        scene.ambient = Color::splat(0.1);
        scene.add(Sphere::new(Vec3::new(0.0, 3.0, 0.0), 1.0, Material::lambert(Color::ONE)));
       
        let ray = Ray::new(Vec3::new(5.0, 1.0, 0.0), Vec3::new(-5.0, -1.0, 0.0));
        let hit = scene.nearest_hit(&ray, EPS, f32::INFINITY).unwrap();
        assert!((hit.p - Vec3::ZERO).length() < EPS);
        let c = shade_pixel(&scene, &ray, &hit);
        assert!((c - Color::splat(0.1)).length() < EPS);
    }

    #[test]
    fn texture_pixel_becomes_the_diffuse_color() {
        // 1 x 1 orange texture on the floor: head-on light gives exactly that orange
        let orange = Color::new(1.0, 0.5, 0.0);
        let tex: &'static Texture = Box::leak(Box::new(Texture::from_pixels(1, 1, vec![orange])));
        let scene = floor_scene(Material::textured(tex, Color::ZERO, 1.0));
        let c = shade_straight_down(&scene, 0.0);
        assert!((c - orange).length() < EPS);
    }

    #[test]
    fn emissive_ignores_lights() {
        let mut scene = Scene::new(Color::ZERO, Color::ZERO); // no lights at all
        scene.add(Plane::new(Vec3::ZERO, Vec3::Y, Material::emissive(Color::splat(0.9))));
        let c = shade_straight_down(&scene, 0.0);
        assert_eq!(c, Color::splat(0.9));
    }

    #[test]
    fn mirror_floor_shows_the_sky() {
        let sky = Color::new(0.2, 0.4, 0.9);
        let mut scene = Scene::new(sky, Color::ZERO); // no lights
        scene.add(Plane::new(Vec3::ZERO, Vec3::Y, Material::lambert(Color::ZERO).with_reflection(1.0)));
        let ray = Ray::new(Vec3::new(0.0, 5.0, 5.0), Vec3::new(0.0, -1.0, -1.0));
        assert!((trace(&scene, &ray, 3) - sky).length() < EPS);
    }

    #[test]
    fn clear_glass_ball_shows_what_is_behind_it() {
        // no lights, red everywhere: almost all the red comes back through the glass
        let mut scene = Scene::new(Color::new(1.0, 0.0, 0.0), Color::ZERO);
        scene.add(Sphere::new(Vec3::ZERO, 1.0, Material::glass(1.5)));
        let ray = Ray::new(Vec3::new(0.0, 0.0, 5.0), Vec3::new(0.0, 0.0, -1.0));
        let c = trace(&scene, &ray, 6);
        assert!(c.x > 0.95 && c.x <= 1.0 + EPS, "red = {}", c.x);
        assert_eq!((c.y, c.z), (0.0, 0.0));
    }

    #[test]
    fn glass_with_no_bounces_left_is_black() {
        // depth 0: only local shading, and glass has no diffuse color
        let mut scene = Scene::new(Color::ONE, Color::splat(0.5));
        scene.add(Sphere::new(Vec3::ZERO, 1.0, Material::glass(1.5)));
        let ray = Ray::new(Vec3::new(0.0, 0.0, 5.0), Vec3::new(0.0, 0.0, -1.0));
        assert_eq!(trace(&scene, &ray, 0), Color::ZERO);
    }

    #[test]
    fn light_behind_surface_contributes_nothing() {
        let mut scene = Scene::new(Color::ZERO, Color::ZERO);
        scene.add(Plane::new(Vec3::ZERO, Vec3::Y, Material::lambert(Color::ONE)));
        scene.add_light(Light::new(Vec3::new(0.0, -10.0, 0.0), Color::ONE)); // under the floor
        let c = shade_straight_down(&scene, 0.0);
        assert_eq!(c, Color::ZERO);
    }
}
