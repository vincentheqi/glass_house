use crate::bvh::{Bvh, Aabb};
use crate::material::Material;
use crate::ray::Ray;
use crate::shape::{LocalHit, Shape};
use crate::transform::Transform;
use glam::{Vec2, Vec3};


const DET_EPS: f32 = 1e-8;



#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Triangle {
    pub v: [usize; 3],
    pub n: [usize; 3],
}


pub struct PolyMesh {
    pub vertices: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub triangles: Vec<Triangle>,
    pub transform: Transform,
    pub material: Material,
    bounds: (Vec3, Vec3),
    bvh: Option<Bvh>,
    use_bvh: bool,
    // Optional UVs per triangle corner (OBJ UV seams need independent indices).
    corner_uvs: Vec<Option<[Vec2; 3]>>,
}

impl PolyMesh {
    pub fn new(
        vertices: Vec<Vec3>,
        normals: Vec<Vec3>,
        triangles: Vec<Triangle>,
        material: Material,
    ) -> Self {
        let bounds = compute_bounds(&vertices);
        let bvh = Bvh::build(&vertices, &triangles);
        let corner_uvs = vec![None; triangles.len()];
        PolyMesh {
            vertices,
            normals,
            triangles,
            transform: Transform::new(Vec3::ZERO, Vec3::ZERO, Vec3::ONE), // identity
            material,
            bounds,
            bvh,
            use_bvh: std::env::var_os("GLASS_HOUSE_BRUTE_FORCE").is_none(),
            corner_uvs,
        }
    }


    pub fn with_transform(mut self, transform: Transform) -> Self {
        self.transform = transform;
        self
    }

    pub fn num_triangles(&self) -> usize {
        self.triangles.len()
    }


    pub fn corners(&self, i: usize) -> [Vec3; 3] {
        let [a, b, c] = self.triangles[i].v;
        [self.vertices[a], self.vertices[b], self.vertices[c]]
    }


    pub fn face_normal(&self, i: usize) -> Vec3 {
        let [a, b, c] = self.corners(i);
        (b - a).cross(c - a).normalize()
    }


    pub fn corner_normals(&self, i: usize) -> [Vec3; 3] {
        if self.normals.is_empty() {
            let f = self.face_normal(i);
            return [f, f, f];
        }
        let [a, b, c] = self.triangles[i].n;
        [self.normals[a], self.normals[b], self.normals[c]]
    }


    pub fn iter(&self) -> impl Iterator<Item = ([Vec3; 3], [Vec3; 3])> + '_ {
        (0..self.triangles.len()).map(move |i| (self.corners(i), self.corner_normals(i)))
    }


    pub fn shading_normal(&self, i: usize, beta: f32, gamma: f32) -> Vec3 {
        let [na, nb, nc] = self.corner_normals(i);
        let alpha = 1.0 - beta - gamma;
        (alpha * na + beta * nb + gamma * nc).normalize()
    }


    pub fn set_flat_normals(&mut self) {
        let normals: Vec<Vec3> = (0..self.triangles.len()).map(|i| self.face_normal(i)).collect();
        self.normals = normals;
        for (i, tri) in self.triangles.iter_mut().enumerate() {
            tri.n = [i, i, i];
        }
    }


    pub fn set_smooth_normals(&mut self) {
        let mut sums = vec![Vec3::ZERO; self.vertices.len()];
        for tri in &self.triangles {
            let [a, b, c] = tri.v;
            let (pa, pb, pc) = (self.vertices[a], self.vertices[b], self.vertices[c]);
            let n = (pb - pa).cross(pc - pa);
            sums[a] += n;
            sums[b] += n;
            sums[c] += n;
        }
        self.normals = sums.into_iter().map(|n| n.normalize_or_zero()).collect();
        for tri in self.triangles.iter_mut() {
            tri.n = tri.v;
        }
    }

    pub fn set_corner_uvs(&mut self, uvs: Vec<Option<[Vec2; 3]>>) {
        assert_eq!(uvs.len(), self.triangles.len());
        self.corner_uvs = uvs;
    }

    pub fn shading_uv(&self, i: usize, beta: f32, gamma: f32) -> Vec2 {
        match self.corner_uvs[i] {
            Some([a, b, c]) => (1.0 - beta - gamma) * a + beta * b + gamma * c,
            None => Vec2::ZERO,
        }
    }

    pub fn bounds(&self) -> (Vec3, Vec3) {
        self.bounds
    }


    pub fn fit_to_height(&mut self, height: f32) {
        let (lo, hi) = self.bounds;
        let s = height / (hi.y - lo.y);
        let base = Vec3::new((lo.x + hi.x) * 0.5, lo.y, (lo.z + hi.z) * 0.5);
        for v in self.vertices.iter_mut() {
            *v = (*v - base) * s;
        }
        self.bounds = compute_bounds(&self.vertices);
        self.bvh = Bvh::build(&self.vertices, &self.triangles);
    }
}


pub fn hit_triangle(
    a: Vec3, b: Vec3, c: Vec3,
    o: Vec3, d: Vec3,
    t_min: f32, t_max: f32,
) -> Option<(f32, f32, f32)> {
    let e1 = b - a;
    let e2 = c - a;
    let p = d.cross(e2);
    let det = e1.dot(p);
    if det.abs() < DET_EPS {
        return None;
    }
    let inv = 1.0 / det;

    let s = o - a;
    let beta = s.dot(p) * inv;
    if beta < 0.0 || beta > 1.0 {
        return None;
    }

    let q = s.cross(e1);
    let gamma = d.dot(q) * inv;
    if gamma < 0.0 || beta + gamma > 1.0 {
        return None;
    }

    let t = e2.dot(q) * inv;
    if t < t_min || t > t_max {
        return None;
    }
    Some((t, beta, gamma))
}


fn compute_bounds(vertices: &[Vec3]) -> (Vec3, Vec3) {
    let mut lo = Vec3::splat(f32::INFINITY);
    let mut hi = Vec3::splat(f32::NEG_INFINITY);
    for &v in vertices {
        lo = lo.min(v);
        hi = hi.max(v);
    }
    let pad = Vec3::splat(1e-4);
    (lo - pad, hi + pad)
}


pub fn hits_box(o: Vec3, d: Vec3, lo: Vec3, hi: Vec3, t_min: f32, t_max: f32) -> bool {
    Aabb { lo, hi }.entry(o, d, t_min, t_max).is_some()
}

impl PolyMesh {
    // Both modes share the same triangle and shading code for a fair comparison.
    fn intersect(&self, ray: &Ray, t_min: f32, t_max: f32, accelerated: bool) -> Option<LocalHit> {
        let o = ray.origin();
        let d = ray.direction();
        if !hits_box(o, d, self.bounds.0, self.bounds.1, t_min, t_max) {
            return None;
        }
        let mut closest = t_max;
        let mut best: Option<(usize, f32, f32)> = None;
        let mut visit = |i: usize, limit: &mut f32| {
            let [a, b, c] = self.corners(i);
            if let Some((t, beta, gamma)) = hit_triangle(a, b, c, o, d, t_min, *limit) {
                // Match the old linear scan on exact ties: later triangle wins.
                if t < *limit || best.is_none_or(|(j, _, _)| i > j) {
                    *limit = t;
                    best = Some((i, beta, gamma));
                }
            }
        };
        if accelerated {
            if let Some(bvh) = &self.bvh {
                bvh.visit(o, d, t_min, &mut closest, &mut visit);
            }
        } else {
            for i in 0..self.triangles.len() {
                visit(i, &mut closest);
            }
        }
        let (i, beta, gamma) = best?;
        let n = self.shading_normal(i, beta, gamma);
        let front_face = self.face_normal(i).dot(d) < 0.0;
        Some(LocalHit { t: closest, n, uv: self.shading_uv(i, beta, gamma), front_face })
    }
}

impl Shape for PolyMesh {
    fn transform(&self) -> &Transform { &self.transform }
    fn material(&self) -> &Material { &self.material }
    fn local_hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<LocalHit> {
        self.intersect(ray, t_min, t_max, self.use_bvh)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mat() -> Material {
        Material::lambert(Vec3::splat(0.8))
    }

    fn close(a: Vec3, b: Vec3) -> bool {
        (a - b).length() < 1e-5
    }


    fn unit_tri() -> [Vec3; 3] {
        [Vec3::ZERO, Vec3::X, Vec3::Y]
    }

    // ---------- Step 1: structure ----------


    fn two_tris() -> PolyMesh {
        let vertices = vec![
            Vec3::new(0.0, 0.0, 0.0), // 0  (shared)
            Vec3::new(1.0, 0.0, 0.0), // 1
            Vec3::new(0.0, 1.0, 0.0), // 2
            Vec3::new(0.0, 0.0, 1.0), // 3
        ];
        let normals = vec![Vec3::Z, Vec3::Y];
        let triangles = vec![
            Triangle { v: [0, 1, 2], n: [0, 0, 0] }, // xy-plane, normal +z
            Triangle { v: [0, 3, 1], n: [1, 1, 1] }, // xz-plane, normal +y
        ];
        PolyMesh::new(vertices, normals, triangles, mat())
    }

    #[test]
    fn counts_triangles() {
        assert_eq!(two_tris().num_triangles(), 2);
    }

    #[test]
    fn corners_follow_the_index_table() {
        assert_eq!(two_tris().corners(1), [Vec3::ZERO, Vec3::Z, Vec3::X]);
    }

    #[test]
    fn face_normal_is_ccw_cross_product() {
        let m = two_tris();
        assert!(close(m.face_normal(0), Vec3::Z));
        assert!(close(m.face_normal(1), Vec3::Y));
    }

    #[test]
    fn one_vertex_can_have_two_normals() {
        let m = two_tris();
        assert_eq!(m.corners(0)[0], m.corners(1)[0]);
        assert_ne!(m.corner_normals(0)[0], m.corner_normals(1)[0]);
    }

    #[test]
    fn no_normals_falls_back_to_face_normal() {
        let mut m = two_tris();
        m.normals.clear();
        assert_eq!(m.corner_normals(0), [Vec3::Z; 3]);
    }

    #[test]
    fn iter_visits_every_triangle() {
        assert_eq!(two_tris().iter().count(), 2);
    }

    // ---------- Step 2: one triangle ----------

    #[test]
    fn triangle_hit_gives_t_and_barycentrics() {
        let [a, b, c] = unit_tri();
        let (t, beta, gamma) =
            hit_triangle(a, b, c, Vec3::new(0.25, 0.25, 1.0), -Vec3::Z, 1e-3, f32::MAX).unwrap();
        assert!((t - 1.0).abs() < 1e-6);
        assert!((beta - 0.25).abs() < 1e-6);
        assert!((gamma - 0.25).abs() < 1e-6);
    }

    #[test]
    fn triangle_miss_outside() {
        let [a, b, c] = unit_tri();
        assert!(hit_triangle(a, b, c, Vec3::new(0.8, 0.8, 1.0), -Vec3::Z, 1e-3, f32::MAX).is_none());
    }

    #[test]
    fn triangle_miss_parallel() {
        let [a, b, c] = unit_tri();
        assert!(hit_triangle(a, b, c, Vec3::new(-1.0, 0.25, 1.0), Vec3::X, 1e-3, f32::MAX).is_none());
    }

    #[test]
    fn triangle_miss_behind() {
        let [a, b, c] = unit_tri();
        assert!(hit_triangle(a, b, c, Vec3::new(0.25, 0.25, -1.0), -Vec3::Z, 1e-3, f32::MAX).is_none());
    }

    // ---------- Step 2: whole mesh ----------

    #[test]
    fn mesh_keeps_nearest_triangle() {

        let vertices = vec![
            Vec3::new(0.0, 0.0, -1.0), Vec3::new(1.0, 0.0, -1.0), Vec3::new(0.0, 1.0, -1.0),
            Vec3::new(0.0, 0.0, 0.0),  Vec3::new(1.0, 0.0, 0.0),  Vec3::new(0.0, 1.0, 0.0),
        ];
        let triangles = vec![
            Triangle { v: [0, 1, 2], n: [0, 0, 0] },
            Triangle { v: [3, 4, 5], n: [0, 0, 0] },
        ];
        let m = PolyMesh::new(vertices, vec![], triangles, mat());
        let ray = Ray::new(Vec3::new(0.25, 0.25, 1.0), -Vec3::Z);
        let h = m.local_hit(&ray, 1e-3, f32::MAX).unwrap();
        assert!((h.t - 1.0).abs() < 1e-6);
        assert!(close(h.n, Vec3::Z));
    }

    #[test]
    fn normal_is_interpolated() {

        let m = PolyMesh::new(
            unit_tri().to_vec(),
            vec![Vec3::Z, Vec3::X, Vec3::Y],
            vec![Triangle { v: [0, 1, 2], n: [0, 1, 2] }],
            mat(),
        );

        let ray = Ray::new(Vec3::new(0.25, 0.25, 1.0), -Vec3::Z);
        let h = m.local_hit(&ray, 1e-3, f32::MAX).unwrap();
        let expected = Vec3::new(0.25, 0.25, 0.5).normalize();
        assert!(close(h.n, expected));
        assert!((h.n.length() - 1.0).abs() < 1e-5);
    }

    #[test]
    fn back_face_normal_flips_toward_ray() {
        let m = PolyMesh::new(
            unit_tri().to_vec(),
            vec![],
            vec![Triangle { v: [0, 1, 2], n: [0, 0, 0] }],
            mat(),
        );

        let ray = Ray::new(Vec3::new(0.25, 0.25, -1.0), Vec3::Z);
        assert!(!m.local_hit(&ray, 1e-3, f32::MAX).unwrap().front_face);
        let h = m.hit(&ray, 1e-3, f32::MAX).unwrap();
        assert!(close(h.n, -Vec3::Z));
        assert!(!h.front_face);
    }

    #[test]
    fn transformed_mesh_hits_in_world_space() {
        let m = PolyMesh::new(
            unit_tri().to_vec(),
            vec![],
            vec![Triangle { v: [0, 1, 2], n: [0, 0, 0] }],
            mat(),
        )
            .with_transform(Transform::new(Vec3::new(0.0, 0.0, -2.0), Vec3::ZERO, Vec3::ONE));
        let ray = Ray::new(Vec3::new(0.25, 0.25, 1.0), -Vec3::Z);
        let h = m.hit(&ray, 1e-3, f32::MAX).unwrap();
        assert!((h.t - 3.0).abs() < 1e-5);
        assert!(close(h.p, Vec3::new(0.25, 0.25, -2.0)));
    }

    // ---------- Step 4B: bounding box ----------

    #[test]
    fn box_test_hits_and_misses() {
        let (lo, hi) = (Vec3::splat(-1.0), Vec3::splat(1.0));
        assert!(hits_box(Vec3::new(0.0, 0.0, 5.0), -Vec3::Z, lo, hi, 1e-3, f32::MAX));  // straight in
        assert!(!hits_box(Vec3::new(3.0, 0.0, 5.0), -Vec3::Z, lo, hi, 1e-3, f32::MAX)); // passes beside
        assert!(!hits_box(Vec3::new(0.0, 0.0, 5.0), Vec3::Z, lo, hi, 1e-3, f32::MAX));  // box is behind
    }

    #[test]
    fn bounds_enclose_all_vertices() {
        let m = two_tris();
        let (lo, hi) = m.bounds();
        for &v in &m.vertices {
            assert!(v.cmpge(lo).all() && v.cmple(hi).all());
        }
    }

    #[test]
    fn fit_to_height_puts_mesh_on_the_ground() {
        let mut m = PolyMesh::new(
            vec![Vec3::new(0.0, 2.0, 0.0), Vec3::new(2.0, 2.0, 0.0), Vec3::new(0.0, 4.0, 0.0)],
            vec![],
            vec![Triangle { v: [0, 1, 2], n: [0, 0, 0] }],
            mat(),
        );
        m.fit_to_height(1.0);
        let min_y = m.vertices.iter().map(|v| v.y).fold(f32::INFINITY, f32::min);
        let max_y = m.vertices.iter().map(|v| v.y).fold(f32::NEG_INFINITY, f32::max);
        assert!(min_y.abs() < 1e-3);         // bottom on y = 0
        assert!((max_y - 1.0).abs() < 1e-3); // 1 unit tall
    }
}

#[cfg(test)]
mod acceleration_tests {
    use super::*;
    #[test]
    fn bvh_matches_brute_force_on_house_and_terrain() {
        let mat = Material::lambert(Vec3::ONE);
        let meshes = [crate::obj::load_obj("models/brick.obj", mat).unwrap(),
            crate::obj::load_obj("models/steel.obj", mat).unwrap(),
            crate::obj::load_obj("models/glass.obj", mat).unwrap(),
            crate::terrain::terrain_mesh(20.0, 16, mat)];
        for mesh in meshes {
            for j in 0..31 {
                for i in 0..31 {
                    let x = -12.0 + i as f32 * 0.8;
                    let z = -12.0 + j as f32 * 0.8;
                    for ray in [Ray::new(Vec3::new(x, 10.0, z), -Vec3::Y),
                                Ray::new(Vec3::new(x, 1.5, -20.0), Vec3::new(0.02, 0.01, 1.0))] {
                        let a = mesh.intersect(&ray, 0.001, 100.0, true);
                        let b = mesh.intersect(&ray, 0.001, 100.0, false);
                        match (a, b) {
                            (Some(a), Some(b)) => {
                                assert!((a.t-b.t).abs() < 1e-5);
                                assert!((a.n-b.n).length() < 1e-5);
                                assert!((a.uv-b.uv).length() < 1e-5);
                                assert_eq!(a.front_face, b.front_face);
                            }
                            (None, None) => {},
                            _ => panic!("BVH/brute-force disagreement: {ray}"),
                        }
                    }
                }
            }
        }
    }
}
