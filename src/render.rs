use crate::camera::Camera;
use crate::film::{Color, Film};
use crate::material::shade;
use crate::ray::Ray;
use crate::scene::{Scene, EPSILON};


/// How many bounces a ray may take through mirrors and glass before we stop.
pub const MAX_DEPTH: u32 = 6;


/// color(ray, depth) from Lecture 9: the nearest hit, shaded; the background on a miss.
pub fn trace(scene: &Scene, ray: &Ray, depth: u32) -> Color {
    match scene.nearest_hit(ray, EPSILON, f32::INFINITY) {
        Some(hit) => shade(scene, ray, &hit, depth),
        None => scene.background_color(ray.direction()),
    }
}


pub fn render(scene: &Scene, camera: &Camera, width: u32, height: u32, samples: u32) -> Film {
    let mut film = Film::new(width, height);
    let n = samples.max(1);

    for y in 0..height {
        for x in 0..width {
            let mut sum = Color::ZERO;

            for sy in 0..n {
                for sx in 0..n {
                    
                    let fx = x as f32 + (sx as f32 + 0.5) / n as f32;
                    let fy = y as f32 + (sy as f32 + 0.5) / n as f32;
                    let s = fx / width as f32;
                    let t = 1.0 - fy / height as f32;

                    let ray = camera.ray(s, t);
                    let color = trace(scene, &ray, MAX_DEPTH);
                    
                    sum += color.clamp(Color::ZERO, Color::ONE);
                }
            }

            film.set_pixel(x, y, sum / (n * n) as f32);
        }
    }
    film
}
