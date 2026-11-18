use crate::film::Color;
use glam::Vec2;
use image::ImageError;
use std::path::Path;


#[derive(Debug, PartialEq)]
pub struct Texture {
    width: u32,
    height: u32,
    pixels: Vec<Color>,
}

impl Texture {
    pub fn from_pixels(width: u32, height: u32, pixels: Vec<Color>) -> Self {
        assert_eq!(pixels.len(), (width * height) as usize, "wrong number of pixels");
        Texture { width, height, pixels }
    }

   
    pub fn load(path: impl AsRef<Path>) -> Result<Self, ImageError> {
        let img = image::open(path)?.to_rgb8();
        let (width, height) = img.dimensions();
        let pixels = img
            .pixels()
            .map(|p| Color::new(p[0] as f32, p[1] as f32, p[2] as f32) / 255.0)
            .collect();
        Ok(Texture { width, height, pixels })
    }

    
    pub fn load_static(path: &str) -> &'static Texture {
        let texture = Texture::load(path).unwrap_or_else(|e| panic!("could not load {path}: {e}"));
        println!("loaded {path}: {} x {}", texture.width, texture.height);
        Box::leak(Box::new(texture))
    }

    pub fn width(&self) -> u32 { self.width }
    pub fn height(&self) -> u32 { self.height }

    
    pub fn sample(&self, uv: Vec2) -> Color {
        let u = uv.x - uv.x.floor();
        let v = uv.y.clamp(0.0, 1.0);
        let x = ((u * self.width as f32) as u32).min(self.width - 1);
        let y = ((v * self.height as f32) as u32).min(self.height - 1);
        self.pixels[(y * self.width + x) as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // 2 x 2 image:  red   green
    //               blue  white
    fn tiny() -> Texture {
        Texture::from_pixels(2, 2, vec![Color::X, Color::Y, Color::Z, Color::ONE])
    }

    #[test]
    fn corners_map_to_the_right_pixels() {
        let t = tiny();
        assert_eq!(t.sample(Vec2::new(0.1, 0.1)), Color::X);   // top-left
        assert_eq!(t.sample(Vec2::new(0.9, 0.1)), Color::Y);   // top-right
        assert_eq!(t.sample(Vec2::new(0.1, 0.9)), Color::Z);   // bottom-left
        assert_eq!(t.sample(Vec2::new(0.9, 0.9)), Color::ONE); // bottom-right
    }

    #[test]
    fn edges_stay_inside_the_image() {
        let t = tiny();
        assert_eq!(t.sample(Vec2::new(0.9, 1.0)), Color::ONE); // v = 1 is the bottom row, not past it
        assert_eq!(t.sample(Vec2::new(1.0, 0.1)), Color::X);   // u = 1 is the same seam as u = 0
    }

    #[test]
    fn u_wraps_and_v_clamps() {
        let t = tiny();
        assert_eq!(t.sample(Vec2::new(1.1, 0.1)), Color::X);  // 1.1 wraps to 0.1
        assert_eq!(t.sample(Vec2::new(-0.1, 0.1)), Color::Y); // -0.1 wraps to 0.9
        assert_eq!(t.sample(Vec2::new(0.1, 5.0)), Color::Z);  // v past the bottom clamps
    }
}
