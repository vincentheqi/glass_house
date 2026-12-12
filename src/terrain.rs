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

/// Existing Blender exports have no vt entries. Supply UVs for the specific brick
/// model: planar floor and caps, cylindrical chimney sides, planar foundation edges.
pub fn map_brick(mesh: &mut PolyMesh) {
    let mut uvs=Vec::with_capacity(mesh.num_triangles());
    for i in 0..mesh.num_triangles() {
        let corners=mesh.corners(i);
        let n=mesh.face_normal(i);
        let chimney=mesh.triangles[i].v.iter().all(|&v|v>=8);
        let mut uv=if n.y.abs()>0.7 {
            corners.map(|p|Vec2::new(p.x/0.80,-p.z/0.32))
        } else if chimney {
            // Cylinder center from models/brick.obj. 13 texture repeats around it.
            corners.map(|p|Vec2::new((p.z+2.5).atan2(p.x+2.4)/std::f32::consts::TAU, -p.y/0.32))
        } else if n.x.abs()>n.z.abs() {
            corners.map(|p|Vec2::new(p.z/0.80,-p.y/0.32))
        } else {
            corners.map(|p|Vec2::new(p.x/0.80,-p.y/0.32))
        };
        if chimney && n.y.abs()<=0.7 {
            // Unwrap each triangle across the cylindrical seam before interpolation.
            let anchor=uv[0].x;
            for p in &mut uv { p.x-= (p.x-anchor).round(); p.x*=13.0; }
        }
        uvs.push(Some(uv));
    }
    mesh.set_corner_uvs(uvs);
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
    #[test] fn brick_uvs_vary_with_position() {
        let mut m=crate::obj::load_obj("models/brick.obj",Material::lambert(Vec3::ONE)).unwrap();
        map_brick(&mut m);
        assert_ne!(m.shading_uv(0,0.0,0.0),m.shading_uv(0,1.0,0.0));
    }
}
