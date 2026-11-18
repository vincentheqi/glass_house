
#![allow(dead_code)]

mod camera;
mod film;
mod light;
mod material;
mod plane;
mod ray;
mod render;
mod scene;
mod shape;
mod sphere;
mod transform;
mod polymesh;
mod meshes;
mod obj;
mod texture;

use camera::Camera;
use film::Color;
use glam::{Quat, Vec3};
use light::Light;
use material::Material;
use render::render;
use scene::Scene;
use sphere::Sphere;
use std::time::Instant;
use texture::Texture;
use transform::Transform;

const WIDTH: u32 = 1024;
const HEIGHT: u32 = 768;
const SAMPLES: u32 = 3;

const EARTH_MAP: &str = "textures/earth-map.jpg";
const UV_GRID: &str = "textures/uv_grid.png";

const EARTH_RADIUS: f32 = 1.8;
const AXIAL_TILT: f32 = 23.4; // degrees



fn earth_transform(spin_deg: f32, tilt_deg: f32) -> Transform {
    let spin = Quat::from_rotation_y(spin_deg.to_radians());
    let tilt = Quat::from_rotation_z(tilt_deg.to_radians());
    Transform::from_parts(Vec3::ZERO, tilt * spin, Vec3::splat(EARTH_RADIUS))
}


fn facing_longitude(longitude_deg: f32) -> f32 {
    -longitude_deg
}



struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 40) as f32 / (1u64 << 24) as f32 // 0..1
    }
    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.next()
    }
}


fn starfield(scene: &mut Scene, count: usize, seed: u64) {
    let mut rng = Lcg(seed);
    for _ in 0..count {
        let center = Vec3::new(rng.range(-34.0, 34.0), rng.range(-26.0, 26.0), rng.range(-80.0, -50.0));
        
        let size = rng.next().powi(3);
        let radius = 0.05 + 0.13 * size;
        let brightness = 0.55 + 0.45 * rng.next();
        let tint = match rng.next() {
            x if x < 0.15 => Color::new(0.75, 0.85, 1.0), // bluish
            x if x < 0.25 => Color::new(1.0, 0.9, 0.75),  // warm
            _ => Color::ONE,
        };
        scene.add(Sphere::new(center, radius, Material::emissive(tint * brightness)));
    }
}



fn scene_uv_grid() -> Scene {
    let mut scene = Scene::new(Color::splat(0.15), Color::splat(0.25));
    let grid = Texture::load_static(UV_GRID);
    scene.add(Sphere::with_transform(earth_transform(0.0, 0.0), Material::textured(grid, Color::ZERO, 1.0)));
    scene.add_light(Light::new(Vec3::new(-4.0, 5.0, 10.0), Color::splat(0.85)));
    scene
}


fn scene_earth_check() -> Scene {
    let mut scene = Scene::new(Color::ZERO, Color::splat(0.25));
    let earth = Texture::load_static(EARTH_MAP);
    scene.add(Sphere::with_transform(earth_transform(0.0, 0.0), Material::textured(earth, Color::ZERO, 1.0)));
    scene.add_light(Light::new(Vec3::new(-4.0, 5.0, 10.0), Color::splat(0.85)));
    scene
}


fn earth_in_space(center_longitude: f32) -> Scene {
    let mut scene = Scene::new(Color::ZERO, Color::splat(0.03)); 
    let earth = Texture::load_static(EARTH_MAP);
    let material = Material::textured(earth, Color::splat(0.25), 40.0); 
    scene.add(Sphere::with_transform(
        earth_transform(facing_longitude(center_longitude), AXIAL_TILT),
        material,
    ));
    starfield(&mut scene, 400, 116);
    scene.add_light(Light::new(Vec3::new(-16.0, 7.0, 26.0), Color::splat(1.1))); 
    scene
}

fn scene_africa_europe() -> Scene { earth_in_space(20.0) }
fn scene_americas() -> Scene { earth_in_space(-75.0) }
fn scene_asia_pacific() -> Scene { earth_in_space(115.0) }


fn main() {
    let aspect = WIDTH as f32 / HEIGHT as f32;
    let front = Vec3::new(0.0, 0.0, 7.0);

    let shots: [(&str, fn() -> Scene, Vec3); 5] = [
        ("p5_test_1_uv_grid.png",        scene_uv_grid,       front),
        ("p5_test_2_earth_check.png",    scene_earth_check,   front),
        ("p5_earth_1_africa_europe.png", scene_africa_europe, Vec3::new(0.0, 1.2, 7.0)),
        ("p5_earth_2_americas.png",      scene_americas,      Vec3::new(0.0, 1.2, 7.0)),
        ("p5_earth_3_asia_pacific.png",  scene_asia_pacific,  Vec3::new(0.0, -0.6, 7.0)),
    ];

    for (filename, build, eye) in shots {
        let camera = Camera::new(eye, Vec3::ZERO, Vec3::Y, 40.0, aspect);
        let scene = build();
        let start = Instant::now();
        let film = render(&scene, &camera, WIDTH, HEIGHT, SAMPLES);
        film.save_png(filename).expect("could not save image");
        println!("saved {filename} in {:.1}s", start.elapsed().as_secs_f32());
    }
}
