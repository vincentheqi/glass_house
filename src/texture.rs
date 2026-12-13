
use crate::film::Color;
use glam::Vec2;
use image::ImageError;
use std::path::Path;

#[derive(Debug, PartialEq)]
pub struct Texture {
    width: u32,
    height: u32,
    pixels: Vec<Color>,
    repeat_v: bool,
}

impl Texture {
    pub fn from_pixels(
        width: u32,
        height: u32,
        pixels: Vec<Color>,
    ) -> Self {
        assert_eq!(
            pixels.len(),
            (width * height) as usize,
            "wrong number of pixels"
        );

        Texture {
            width,
            height,
            pixels,
            repeat_v: false,
        }
    }

    pub fn load(path: impl AsRef<Path>) -> Result<Self, ImageError> {
        let img = image::open(path)?.to_rgb8();
        let (width, height) = img.dimensions();

        let pixels = img
            .pixels()
            .map(|p| {
                Color::new(
                    p[0] as f32,
                    p[1] as f32,
                    p[2] as f32,
                ) / 255.0
            })
            .collect();

        Ok(Texture {
            width,
            height,
            pixels,
            repeat_v: false,
        })
    }

    pub fn load_static(path: &str) -> &'static Texture {
        let texture = Texture::load(path)
            .unwrap_or_else(|e| {
                panic!("could not load {path}: {e}")
            });

        println!(
            "loaded {path}: {} x {}",
            texture.width,
            texture.height
        );

        Box::leak(Box::new(texture))
    }

    pub fn load_static_tiled(path: &str) -> &'static Texture {
        let mut texture = Texture::load(path)
            .unwrap_or_else(|e| {
                panic!("could not load {path}: {e}")
            });

        texture.repeat_v = true;

        Box::leak(Box::new(texture))
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn sample(&self, uv: Vec2) -> Color {
        // Use bilinear filtering for repeating textures,
        // such as the grass and brick textures.
        if self.repeat_v {
            return self.sample_bilinear_tiled(uv);
        }

        // Preserve nearest-neighbor sampling for
        // non-tiled textures, including the UV grid.
        let u = uv.x - uv.x.floor();
        let v = uv.y.clamp(0.0, 1.0);

        let x = ((u * self.width as f32) as u32)
            .min(self.width - 1);

        let y = ((v * self.height as f32) as u32)
            .min(self.height - 1);

        self.pixels[(y * self.width + x) as usize]
    }

    fn sample_bilinear_tiled(&self, uv: Vec2) -> Color {
        // Convert UV coordinates into texture coordinates.
        // Texel centers are at (i + 0.5) / dimension.
        let x = (uv.x - uv.x.floor())
            * self.width as f32 - 0.5;

        let y = (uv.y - uv.y.floor())
            * self.height as f32 - 0.5;

        // Find the top-left neighboring texel.
        let x0 = x.floor() as i64;
        let y0 = y.floor() as i64;

        // Fractional offsets used for interpolation.
        let fx = x - x.floor();
        let fy = y - y.floor();

        // Retrieve a texel while wrapping both coordinates.
        let at = |ix: i64, iy: i64| {
            let ix = ix.rem_euclid(self.width as i64) as usize;
            let iy = iy.rem_euclid(self.height as i64) as usize;

            self.pixels[iy * self.width as usize + ix]
        };

        // Blend the top two neighboring texels.
        let top = at(x0, y0)
            .lerp(at(x0 + 1, y0), fx);

        // Blend the bottom two neighboring texels.
        let bottom = at(x0, y0 + 1)
            .lerp(at(x0 + 1, y0 + 1), fx);

        // Blend vertically to obtain the final color.
        top.lerp(bottom, fy)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // 2 x 2 image:
    // red   green
    // blue  white
    fn tiny() -> Texture {
        Texture::from_pixels(
            2,
            2,
            vec![
                Color::X,
                Color::Y,
                Color::Z,
                Color::ONE,
            ],
        )
    }

    #[test]
    fn corners_map_to_the_right_pixels() {
        let t = tiny();

        assert_eq!(
            t.sample(Vec2::new(0.1, 0.1)),
            Color::X
        );

        assert_eq!(
            t.sample(Vec2::new(0.9, 0.1)),
            Color::Y
        );

        assert_eq!(
            t.sample(Vec2::new(0.1, 0.9)),
            Color::Z
        );

        assert_eq!(
            t.sample(Vec2::new(0.9, 0.9)),
            Color::ONE
        );
    }

    #[test]
    fn edges_stay_inside_the_image() {
        let t = tiny();

        // v = 1 is the bottom row, not past it.
        assert_eq!(
            t.sample(Vec2::new(0.9, 1.0)),
            Color::ONE
        );

        // u = 1 is the same seam as u = 0.
        assert_eq!(
            t.sample(Vec2::new(1.0, 0.1)),
            Color::X
        );
    }

    #[test]
    fn tiled_v_wraps_in_both_directions() {
        let mut t = tiny();
        t.repeat_v = true;

        assert_eq!(
            t.sample(Vec2::new(0.25, 1.25)),
            Color::X
        );

        assert_eq!(
            t.sample(Vec2::new(0.25, -0.25)),
            Color::Z
        );
    }

    #[test]
    fn tiled_bilinear_blends_four_texels_and_wraps_seam() {
        let mut t = tiny();
        t.repeat_v = true;

        let expected = Color::splat(0.5);

        // The center of the texture should blend all four pixels.
        assert!(
            (t.sample(Vec2::new(0.5, 0.5)) - expected)
                .length() < 1e-6
        );

        // Opposite horizontal edges should match.
        assert!(
            (t.sample(Vec2::new(0.0, 0.25))
                - t.sample(Vec2::new(1.0, 0.25)))
                .length() < 1e-6
        );

        // The horizontal seam should blend the red and green pixels.
        assert!(
            (t.sample(Vec2::new(0.0, 0.25))
                - (Color::X + Color::Y) * 0.5)
                .length() < 1e-6
        );
    }

    #[test]
    fn u_wraps_and_v_clamps() {
        let t = tiny();

        // 1.1 wraps to 0.1.
        assert_eq!(
            t.sample(Vec2::new(1.1, 0.1)),
            Color::X
        );

        // -0.1 wraps to 0.9.
        assert_eq!(
            t.sample(Vec2::new(-0.1, 0.1)),
            Color::Y
        );

        // v past the bottom clamps.
        assert_eq!(
            t.sample(Vec2::new(0.1, 5.0)),
            Color::Z
        );
    }
}
