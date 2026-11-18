use crate::material::Material;
use crate::polymesh::{PolyMesh, Triangle};
use glam::Vec3;
use std::f32::consts::PI;


fn mesh_from(vertices: Vec<Vec3>, faces: &[[usize; 3]], material: Material) -> PolyMesh {
    let triangles = faces.iter().map(|&v| Triangle { v, n: v }).collect();
    PolyMesh::new(vertices, vec![], triangles, material)
}


pub fn pyramid(height: f32, material: Material) -> PolyMesh {
    let vertices = vec![
        Vec3::new(-1.0, 0.0, -1.0),  // 0 back-left
        Vec3::new(1.0, 0.0, -1.0),   // 1 back-right
        Vec3::new(1.0, 0.0, 1.0),    // 2 front-right
        Vec3::new(-1.0, 0.0, 1.0),   // 3 front-left
        Vec3::new(0.0, height, 0.0), // 4 apex
    ];

    let faces = [
        [3, 2, 4], // front (+z)
        [2, 1, 4], // right (+x)
        [1, 0, 4], // back  (-z)
        [0, 3, 4], // left  (-x)
        [0, 1, 2], // base  (-y), two triangles
        [0, 2, 3],
    ];
    let mut m = mesh_from(vertices, &faces, material);
    m.set_flat_normals();
    m
}


pub fn curved_strip(segments: usize, height: f32, material: Material) -> PolyMesh {
    let mut vertices = Vec::new();
    for k in 0..=segments {
        let theta = PI * k as f32 / segments as f32; // 0 .. π
        let (x, z) = (theta.cos(), theta.sin());
        vertices.push(Vec3::new(x, 0.0, z));    // 2k     bottom
        vertices.push(Vec3::new(x, height, z)); // 2k + 1 top
    }
    let mut faces = Vec::new();
    for k in 0..segments {
        let (b0, t0, b1, t1) = (2 * k, 2 * k + 1, 2 * k + 2, 2 * k + 3);
        faces.push([b0, t0, b1]); // one quad = two triangles
        faces.push([t0, t1, b1]);
    }
    let mut m = mesh_from(vertices, &faces, material);
    m.set_smooth_normals();
    m
}

/// A closed box centered at the origin with flat normals. `size` is the full width,
/// height and depth. Used for glass panes: refraction needs a front and a back face.
pub fn cuboid(size: Vec3, material: Material) -> PolyMesh {
    let h = size / 2.0;
    let vertices = vec![
        Vec3::new(-h.x, -h.y, -h.z), // 0
        Vec3::new(h.x, -h.y, -h.z),  // 1
        Vec3::new(h.x, h.y, -h.z),   // 2
        Vec3::new(-h.x, h.y, -h.z),  // 3
        Vec3::new(-h.x, -h.y, h.z),  // 4
        Vec3::new(h.x, -h.y, h.z),   // 5
        Vec3::new(h.x, h.y, h.z),    // 6
        Vec3::new(-h.x, h.y, h.z),   // 7
    ];
    // counter-clockwise seen from outside, so every face normal points out
    let faces = [
        [4, 5, 6], [4, 6, 7], // front  (+z)
        [1, 0, 3], [1, 3, 2], // back   (-z)
        [5, 1, 2], [5, 2, 6], // right  (+x)
        [0, 4, 7], [0, 7, 3], // left   (-x)
        [7, 6, 2], [7, 2, 3], // top    (+y)
        [0, 1, 5], [0, 5, 4], // bottom (-y)
    ];
    let mut m = mesh_from(vertices, &faces, material);
    m.set_flat_normals();
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mat() -> Material {
        Material::lambert(Vec3::splat(0.8))
    }

    #[test]
    fn cuboid_has_twelve_outward_faces() {
        let m = cuboid(Vec3::new(2.0, 1.0, 0.1), mat());
        assert_eq!(m.num_triangles(), 12);
        for i in 0..12 {
            let [a, b, c] = m.corners(i);
            let center = (a + b + c) / 3.0;
            assert!(m.face_normal(i).dot(center) > 0.0, "face {i} points inward");
        }
    }

    fn centroid(m: &PolyMesh, i: usize) -> Vec3 {
        let [a, b, c] = m.corners(i);
        (a + b + c) / 3.0
    }

    #[test]
    fn pyramid_counts() {
        let m = pyramid(1.5, mat());
        assert_eq!(m.vertices.len(), 5);
        assert_eq!(m.num_triangles(), 6);
    }

    #[test]
    fn pyramid_faces_point_outward() {
        let m = pyramid(1.5, mat());
        let inside = Vec3::new(0.0, 0.3, 0.0);
        for i in 0..m.num_triangles() {
            assert!(m.face_normal(i).dot(centroid(&m, i) - inside) > 0.0, "triangle {i} is inside-out");
        }
    }

    #[test]
    fn pyramid_apex_has_four_normals() {
        let m = pyramid(1.5, mat());
        let mut apex_normals = Vec::new();
        for (i, tri) in m.triangles.iter().enumerate() {
            if let Some(corner) = tri.v.iter().position(|&v| v == 4) {
                apex_normals.push(m.corner_normals(i)[corner]);
            }
        }
        assert_eq!(apex_normals.len(), 4);
        for a in 0..4 {
            for b in (a + 1)..4 {
                assert!((apex_normals[a] - apex_normals[b]).length() > 0.1);
            }
        }
    }

    #[test]
    fn smooth_pyramid_apex_points_straight_up() {

        let mut m = pyramid(1.5, mat());
        m.set_smooth_normals();
        assert!((m.normals[4] - Vec3::Y).length() < 1e-5);
    }

    #[test]
    fn strip_counts() {
        let m = curved_strip(8, 2.0, mat());
        assert_eq!(m.vertices.len(), 18);
        assert_eq!(m.num_triangles(), 16);
    }

    #[test]
    fn strip_faces_point_away_from_axis() {
        let m = curved_strip(8, 2.0, mat());
        for i in 0..m.num_triangles() {
            let c = centroid(&m, i);
            let radial = Vec3::new(c.x, 0.0, c.z);
            assert!(m.face_normal(i).dot(radial) > 0.0, "triangle {i} is inside-out");
        }
    }

    #[test]
    fn strip_shares_one_unit_normal_per_vertex() {
        let m = curved_strip(8, 2.0, mat());
        assert_eq!(m.normals.len(), m.vertices.len());
        for tri in &m.triangles {
            assert_eq!(tri.n, tri.v);
        }
        for n in &m.normals {
            assert!((n.length() - 1.0).abs() < 1e-5);
        }
    }

    #[test]
    fn strip_middle_normal_faces_camera() {
        let m = curved_strip(8, 2.0, mat());
        assert!(m.normals[8].z > 0.99);
    }
}