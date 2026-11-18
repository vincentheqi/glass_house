use crate::film::Color;
use crate::ray::Ray;
use crate::scene::Scene;
use crate::shape::Hit;
use crate::texture::Texture;
use glam::Vec2;


#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Material {
    pub diffuse: Color,
    pub specular: Color,
    pub shininess: f32,
    pub texture: Option<&'static Texture>, 
    pub emissive: Color, 
}

impl Material {
    pub fn new(diffuse: Color, specular: Color, shininess: f32) -> Self {
        Material { diffuse, specular, shininess, texture: None, emissive: Color::ZERO }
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

    
    pub fn diffuse_at(&self, uv: Vec2) -> Color {
        match self.texture {
            Some(texture) => self.diffuse * texture.sample(uv),
            None => self.diffuse,
        }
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
    fn light_behind_surface_contributes_nothing() {
        let mut scene = Scene::new(Color::ZERO, Color::ZERO);
        scene.add(Plane::new(Vec3::ZERO, Vec3::Y, Material::lambert(Color::ONE)));
        scene.add_light(Light::new(Vec3::new(0.0, -10.0, 0.0), Color::ONE)); // under the floor
        let c = shade_straight_down(&scene, 0.0);
        assert_eq!(c, Color::ZERO);
    }
}
