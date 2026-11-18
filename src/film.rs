use glam::Vec3;
use image::{Rgb, RgbImage};
use std::path::Path;

pub type Color = Vec3;

pub struct Film{
    width: u32,
    height: u32,
    pixels: Vec<Color>,
}

impl Film {
    pub fn new(width: u32, height: u32) -> Self {
        Film {
            width,
            height,
            pixels: vec![Color::ZERO; (width * height) as usize],
        }
    }

    pub fn width(&self) -> u32 { self.width }
    pub fn height(&self) -> u32 { self.height }


    fn index(&self, x: u32, y: u32) -> usize {
        assert!(x < self.width && y < self.height, "pixel ({x}, {y}) is outside the film");
        (y * self.width + x) as usize
    }

    pub fn set_pixel(&mut self, x: u32, y: u32, c: Color) {
        let i = self.index(x, y);
        self.pixels[i] = c;
    }

    pub fn get_pixel(&self, x: u32, y: u32) -> Color {
        self.pixels[self.index(x, y)]
    }


    pub fn save_png(&self, path: impl AsRef<Path>) -> Result<(), image::ImageError> {
        let img = RgbImage::from_fn(self.width, self.height, |x, y| {
            let c = self.get_pixel(x, y);
            Rgb([to_byte(c.x), to_byte(c.y), to_byte(c.z)])
        });
        img.save(path)
    }
}


fn to_byte(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_film_is_black() {
        let film = Film::new(4, 3);
        assert_eq!(film.width(), 4);
        assert_eq!(film.height(), 3);
        for y in 0..3 {
            for x in 0..4 {
                assert_eq!(film.get_pixel(x, y), Color::ZERO);
            }
        }
    }

    #[test]
    fn set_then_get() {
        let mut film = Film::new(4, 3);
        let red = Color::new(1.0, 0.0, 0.0);
        film.set_pixel(2, 1, red);
        assert_eq!(film.get_pixel(2, 1), red);
        assert_eq!(film.get_pixel(1, 2), Color::ZERO); 
    }

    #[test]
    #[should_panic]
    fn out_of_bounds_panics() {
        let film = Film::new(4, 3);
        film.get_pixel(4, 0); // x must be < 4
    }

    #[test]
    fn color_to_byte_conversion() {
        assert_eq!(to_byte(0.0), 0);
        assert_eq!(to_byte(1.0), 255);
        assert_eq!(to_byte(0.5), 128);
        assert_eq!(to_byte(-0.3), 0);   
        assert_eq!(to_byte(1.7), 255);  
    }

    #[test]
    fn save_and_reload_png() {
        let mut film = Film::new(4, 3);
        film.set_pixel(0, 0, Color::new(1.0, 0.0, 0.0)); // top-left red
        film.set_pixel(3, 2, Color::new(0.0, 0.0, 1.0)); // bottom-right blue

        let path = std::env::temp_dir().join("film_roundtrip_test.png");
        film.save_png(&path).expect("save failed");

        let img = image::open(&path).expect("reload failed").to_rgb8();
        assert_eq!(img.dimensions(), (4, 3));
        assert_eq!(img.get_pixel(0, 0).0, [255, 0, 0]);
        assert_eq!(img.get_pixel(3, 2).0, [0, 0, 255]);
        assert_eq!(img.get_pixel(1, 1).0, [0, 0, 0]);
    }

    #[test]
    fn write_gradient_for_visual_check() {
        // Red increases left→right, green increases top→bottom.
        // Expected look: black top-left, red top-right, green bottom-left, yellow bottom-right.
        let (w, h) = (256, 256);
        let mut film = Film::new(w, h);
        for y in 0..h {
            for x in 0..w {
                let r = x as f32 / (w - 1) as f32;
                let g = y as f32 / (h - 1) as f32;
                film.set_pixel(x, y, Color::new(r, g, 0.0));
            }
        }
        film.save_png("film_test.png").expect("save failed");
    }
}