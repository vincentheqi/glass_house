//! Perlin gradient noise (Perlin 1985, with the quintic fade from Perlin 2002).
//! Used to give the lawn large, gentle color patches so the repeating grass
//! texture does not show a pattern across the whole field.
use glam::Vec2;

/// A pseudo-random unit gradient for each integer lattice point.
fn gradient(i: i32, j: i32) -> Vec2 {
    let mut h = (i as u32).wrapping_mul(0x8da6_b343) ^ (j as u32).wrapping_mul(0xd816_3841);
    h ^= h >> 13;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 16;
    let angle = (h & 0xffff) as f32 / 65536.0 * std::f32::consts::TAU;
    Vec2::new(angle.cos(), angle.sin())
}

/// 6t^5 - 15t^4 + 10t^3: smooth, with zero first and second derivative at 0 and 1.
fn fade(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// Noise in about [-1, 1]. It is 0 at every lattice point and changes smoothly between.
pub fn perlin(p: Vec2) -> f32 {
    let (i, j) = (p.x.floor() as i32, p.y.floor() as i32);
    let f = p - p.floor();
    let corner = |di: i32, dj: i32| gradient(i + di, j + dj).dot(f - Vec2::new(di as f32, dj as f32));
    let (u, v) = (fade(f.x), fade(f.y));
    let bottom = corner(0, 0) + u * (corner(1, 0) - corner(0, 0));
    let top = corner(0, 1) + u * (corner(1, 1) - corner(0, 1));
    // the largest possible value of 2D gradient noise is 1/sqrt(2)
    std::f32::consts::SQRT_2 * (bottom + v * (top - bottom))
}

/// Several octaves of noise, each twice the frequency and half the amplitude
/// ("fractal sum", Perlin 1985). Still in [-1, 1].
pub fn fractal(p: Vec2, octaves: u32) -> f32 {
    let (mut sum, mut amplitude, mut total, mut q) = (0.0, 1.0, 0.0, p);
    for _ in 0..octaves {
        sum += amplitude * perlin(q);
        total += amplitude;
        amplitude *= 0.5;
        q = q * 2.0 + Vec2::new(17.3, -9.1); // offset so octaves do not line up at 0
    }
    sum / total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_at_lattice_points() {
        for (x, y) in [(0, 0), (3, -7), (-12, 5)] {
            assert!(perlin(Vec2::new(x as f32, y as f32)).abs() < 1e-6);
        }
    }

    #[test]
    fn stays_in_range_and_is_not_constant() {
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for k in 0..20_000 {
            let p = Vec2::new((k % 200) as f32 * 0.137, (k / 200) as f32 * 0.173);
            let n = fractal(p, 4);
            lo = lo.min(n);
            hi = hi.max(n);
        }
        assert!(lo >= -1.0 && hi <= 1.0, "{lo} {hi}");
        assert!(hi - lo > 0.8, "too flat: {lo} {hi}");
    }

    #[test]
    fn continuous() {
        let p = Vec2::new(4.3, -2.71);
        let d = Vec2::splat(1e-3);
        assert!((perlin(p) - perlin(p + d)).abs() < 1e-2);
    }

    #[test]
    fn same_input_same_output() {
        let p = Vec2::new(1.25, 8.5);
        assert_eq!(fractal(p, 4), fractal(p, 4));
    }
}
