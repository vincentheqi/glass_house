use crate::camera::Camera;
use crate::film::{Color, Film};
use crate::material::shade_pixel;
use crate::scene::{Scene, EPSILON};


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
                    let color = match scene.nearest_hit(&ray, EPSILON, f32::INFINITY) {
                        Some(hit) => shade_pixel(scene, &ray, &hit),
                        None => scene.background,
                    };
                    
                    sum += color.clamp(Color::ZERO, Color::ONE);
                }
            }

            film.set_pixel(x, y, sum / (n * n) as f32);
        }
    }
    film
}
