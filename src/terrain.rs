//! A deterministic, gently rolling lawn, with a level foundation beneath the house.
use crate::material::Material;
use crate::polymesh::{PolyMesh, Triangle};
use glam::{Vec2, Vec3};

pub fn height(x: f32, z: f32) -> f32 {
    // House footprint is about +/-8.535 m by +/-4.877 m.
    let outside = (x.abs()-10.0).max(z.abs()-6.0).max(0.0);
    let t=(outside/12.0).clamp(0.0,1.0);
    let blend=t*t*(3.0-2.0*t);
    -0.005 + blend*(-0.20 + 0.30*(x*0.16).sin()*(z*0.13).cos() + 0.15*(z*0.22+x*0.07).sin())
}

pub fn terrain_mesh(size: f32, cells: usize, material: Material) -> PolyMesh {
    assert!(size>0.0 && cells>0);
    let stride=cells+1;
    let mut vertices=Vec::with_capacity(stride*stride);
    for j in 0..=cells {
        for i in 0..=cells {
            let x=size*(i as f32/cells as f32-0.5);
            let z=size*(j as f32/cells as f32-0.5);
            vertices.push(Vec3::new(x,height(x,z),z));
        }
    }
    let mut triangles=Vec::with_capacity(2*cells*cells);
    for j in 0..cells {
        for i in 0..cells {
            let a=j*stride+i;
            let (b,c,d)=(a+1,a+stride,a+stride+1);
            // Counterclockwise viewed from above: geometric normals face +Y.
            for v in [[a,c,b],[b,c,d]] { triangles.push(Triangle {v,n:v}); }
        }
    }
    let uvs=triangles.iter().map(|t| Some(t.v.map(|i| {
        let p=vertices[i]; Vec2::new(p.x/2.0,-p.z/2.0)
    }))).collect();
    let mut mesh=PolyMesh::new(vertices,vec![],triangles,material);
    mesh.set_smooth_normals();
    mesh.set_corner_uvs(uvs);
    mesh
}

/// Brick tile size in meters: one texture repeat is 0.80 m wide and 0.32 m tall.
const BRICK_W: f32 = 0.80;
const BRICK_H: f32 = 0.32;

/// Existing Blender exports have no vt entries, so we compute UVs for the brick mesh.
/// Floors and caps get planar UVs, flat walls get planar UVs along the wall, and round
/// parts (the cylinder) get cylindrical UVs around their own axis.
///
/// Round parts are found from the geometry, not from vertex order: the mesh is split into
/// connected pieces (triangles that share vertices), and a piece whose side faces point in
/// many different directions is a cylinder. Its axis is the center of its bounding box.
pub fn map_brick(mesh: &mut PolyMesh) {
    let pieces = connected_pieces(mesh);
    let round = round_pieces(mesh, &pieces);

    let mut uvs = Vec::with_capacity(mesh.num_triangles());
    for i in 0..mesh.num_triangles() {
        let corners = mesh.corners(i);
        let n = mesh.face_normal(i);
        let piece = pieces[mesh.triangles[i].v[0]];
        let uv = if n.y.abs() > 0.7 {
            corners.map(|p| Vec2::new(p.x / BRICK_W, -p.z / BRICK_H))
        } else if let Some(&(center, repeats)) = round.get(&piece) {
            cylinder_uv(corners, center, repeats)
        } else if n.x.abs() > n.z.abs() {
            corners.map(|p| Vec2::new(p.z / BRICK_W, -p.y / BRICK_H))
        } else {
            corners.map(|p| Vec2::new(p.x / BRICK_W, -p.y / BRICK_H))
        };
        uvs.push(Some(uv));
    }
    mesh.set_corner_uvs(uvs);
}

/// u goes once around the axis (scaled to a whole number of bricks so the seam matches),
/// v goes up the side.
fn cylinder_uv(corners: [Vec3; 3], center: Vec2, repeats: f32) -> [Vec2; 3] {
    let mut uv = corners.map(|p| {
        let angle = (p.z - center.y).atan2(p.x - center.x);
        Vec2::new(angle / std::f32::consts::TAU, -p.y / BRICK_H)
    });
    // A triangle that straddles the seam (angle jumps from +pi to -pi) is unwrapped so
    // its three corners are on the same side before interpolation.
    let anchor = uv[0].x;
    for p in &mut uv {
        p.x -= (p.x - anchor).round();
        p.x *= repeats;
    }
    uv
}

/// Label each vertex with the piece it belongs to (union-find over triangle edges).
fn connected_pieces(mesh: &PolyMesh) -> Vec<usize> {
    fn root(parent: &mut [usize], mut a: usize) -> usize {
        while parent[a] != a {
            parent[a] = parent[parent[a]];
            a = parent[a];
        }
        a
    }
    let mut parent: Vec<usize> = (0..mesh.vertices.len()).collect();
    for t in &mesh.triangles {
        for k in 1..3 {
            let (a, b) = (root(&mut parent, t.v[0]), root(&mut parent, t.v[k]));
            parent[a] = b;
        }
    }
    (0..parent.len()).map(|v| root(&mut parent, v)).collect()
}

/// For each round piece: the (x, z) center of its axis and how many bricks fit around it.
fn round_pieces(mesh: &PolyMesh, pieces: &[usize]) -> std::collections::HashMap<usize, (Vec2, f32)> {
    use std::collections::HashMap;
    // Distinct side-face directions per piece. A box has 4; a cylinder has one per segment.
    let mut directions: HashMap<usize, Vec<Vec3>> = HashMap::new();
    for i in 0..mesh.num_triangles() {
        let n = mesh.face_normal(i);
        if n.y.abs() > 0.7 {
            continue;
        }
        let dirs = directions.entry(pieces[mesh.triangles[i].v[0]]).or_default();
        if !dirs.iter().any(|d| d.dot(n) > 0.999) {
            dirs.push(n);
        }
    }
    let mut round = HashMap::new();
    for (piece, dirs) in directions {
        if dirs.len() <= 8 {
            continue;
        }
        let (mut lo, mut hi) = (Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY));
        for (v, p) in mesh.vertices.iter().enumerate() {
            if pieces[v] == piece {
                lo = lo.min(Vec2::new(p.x, p.z));
                hi = hi.max(Vec2::new(p.x, p.z));
            }
        }
        let radius = 0.5 * (hi.x - lo.x);
        let repeats = (std::f32::consts::TAU * radius / BRICK_W).round().max(1.0);
        round.insert(piece, ((lo + hi) * 0.5, repeats));
    }
    round
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn ground_is_flat_under_house_and_faces_up() {
        let m=terrain_mesh(40.0,20,Material::lambert(Vec3::ONE));
        assert_eq!(m.num_triangles(),800);
        assert_eq!(height(8.5,4.8),height(0.0,0.0));
        assert!(m.normals.iter().all(|n|n.y>0.0));
    }
    #[test] fn finds_the_cylinder_from_geometry() {
        let m=crate::obj::load_obj("models/brick.obj",Material::lambert(Vec3::ONE)).unwrap();
        let round=round_pieces(&m,&connected_pieces(&m));
        assert_eq!(round.len(),1, "exactly one round piece: the cylinder");
        let (center,repeats)=*round.values().next().unwrap();
        assert!((center-Vec2::new(-2.4,-2.5)).length()<0.01, "center {center}");
        assert_eq!(repeats,13.0);
    }
    #[test] fn cylinder_uvs_do_not_jump_at_the_seam() {
        // Two corners just either side of the -x seam (angle +pi and -pi).
        let c=[Vec3::new(-1.0,0.0,0.01),Vec3::new(-1.0,0.0,-0.01),Vec3::new(-1.0,1.0,0.01)];
        let uv=cylinder_uv(c,Vec2::ZERO,13.0);
        assert!((uv[0].x-uv[1].x).abs()<0.1, "{uv:?}");
    }
    #[test] fn brick_uvs_vary_with_position() {
        let mut m=crate::obj::load_obj("models/brick.obj",Material::lambert(Vec3::ONE)).unwrap();
        map_brick(&mut m);
        assert_ne!(m.shading_uv(0,0.0,0.0),m.shading_uv(0,1.0,0.0));
    }
}
