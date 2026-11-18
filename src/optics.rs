use glam::Vec3;

/// Typical index of refraction of window glass.
pub const IOR_GLASS: f32 = 1.5;

/// Mirror direction (Lecture 9): r = d − 2(d·n)n
pub fn reflect(d: Vec3, n: Vec3) -> Vec3 {
    d - 2.0 * d.dot(n) * n
}

/// Refraction direction from Snell's law (Lecture 10):
///     t = η[d − n(d·n)] − n·√(1 − η²(1 − (d·n)²))
/// `d` is the incoming direction, `n` the normal on the side the ray comes from
/// (so d·n < 0), and η = n_from / n_to.
/// Returns None when the value under the square root is negative:
/// that is total internal reflection, and no light is transmitted.
pub fn refract(d: Vec3, n: Vec3, eta: f32) -> Option<Vec3> {
    let d_dot_n = d.dot(n);
    let k = 1.0 - eta * eta * (1.0 - d_dot_n * d_dot_n);
    if k < 0.0 {
        return None;
    }
    Some(eta * (d - n * d_dot_n) - n * k.sqrt())
}

/// Schlick's approximation of the Fresnel reflectance (Lecture 10):
///     R = R0 + (1 − R0)(1 − cos θ)^5,   R0 = ((n − 1) / (n + 1))²
/// `cos_theta` is the angle on the air side of the surface.
/// R is the fraction of light reflected; 1 − R is refracted.
pub fn schlick(cos_theta: f32, ior: f32) -> f32 {
    let r0 = ((ior - 1.0) / (ior + 1.0)).powi(2);
    r0 + (1.0 - r0) * (1.0 - cos_theta).powi(5)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f32 = 1e-5;
    fn close(a: Vec3, b: Vec3) -> bool { (a - b).length() < EPS }

    /// A unit direction going down into the y = 0 surface, at `deg` degrees from the normal.
    fn incoming(deg: f32) -> Vec3 {
        let a = deg.to_radians();
        Vec3::new(a.sin(), -a.cos(), 0.0)
    }

    #[test]
    fn reflect_bounces_off_a_floor() {
        let r = reflect(incoming(45.0), Vec3::Y);
        assert!(close(r, Vec3::new(45f32.to_radians().sin(), 45f32.to_radians().cos(), 0.0)));
    }

    #[test]
    fn head_on_refraction_goes_straight_through() {
        let t = refract(-Vec3::Y, Vec3::Y, 1.0 / IOR_GLASS).unwrap();
        assert!(close(t, -Vec3::Y));
    }

    #[test]
    fn refraction_obeys_snells_law() {
        // air → glass at 30°: sin φ = sin 30° / 1.5
        let t = refract(incoming(30.0), Vec3::Y, 1.0 / IOR_GLASS).unwrap();
        assert!((t.length() - 1.0).abs() < EPS, "refracted ray must stay unit length");
        let sin_phi = t.x; // the sine of the angle from −n, since t is a unit vector
        assert!((sin_phi - 30f32.to_radians().sin() / IOR_GLASS).abs() < EPS);
        assert!(t.y < 0.0, "the ray keeps going into the glass");
    }

    #[test]
    fn glass_bends_toward_the_normal() {
        let t = refract(incoming(60.0), Vec3::Y, 1.0 / IOR_GLASS).unwrap();
        assert!(t.x < incoming(60.0).x); // smaller angle inside the denser medium
    }

    #[test]
    fn total_internal_reflection_past_the_critical_angle() {
        // glass → air: critical angle = asin(1/1.5) ≈ 41.8°
        assert!(refract(incoming(40.0), Vec3::Y, IOR_GLASS).is_some());
        assert!(refract(incoming(45.0), Vec3::Y, IOR_GLASS).is_none());
    }

    #[test]
    fn entering_then_exiting_a_flat_pane_restores_the_direction() {
        let d = incoming(35.0);
        let inside = refract(d, Vec3::Y, 1.0 / IOR_GLASS).unwrap();
        let out = refract(inside, Vec3::Y, IOR_GLASS).unwrap(); // parallel back face
        assert!(close(out, d));
    }

    #[test]
    fn schlick_is_four_percent_head_on_and_one_at_grazing() {
        assert!((schlick(1.0, IOR_GLASS) - 0.04).abs() < EPS);
        assert!((schlick(0.0, IOR_GLASS) - 1.0).abs() < EPS);
        assert!(schlick(0.5, IOR_GLASS) > 0.04 && schlick(0.5, IOR_GLASS) < 1.0);
    }
}
