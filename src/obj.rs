use crate::material::Material;
use crate::polymesh::{PolyMesh, Triangle};
use glam::Vec3;
use std::fs;


pub fn load_obj(path: &str, material: Material) -> Result<PolyMesh, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("could not read {path}: {e}"))?;
    parse_obj(&text, material).map_err(|e| format!("{path}: {e}"))
}


pub fn parse_obj(text: &str, material: Material) -> Result<PolyMesh, String> {
    let mut vertices = Vec::new();
    let mut normals = Vec::new();
    let mut triangles = Vec::new();
    let mut missing_normals = false;

    for (i, line) in text.lines().enumerate() {
        let line_no = i + 1;
        let mut parts = line.split_whitespace();

        match parts.next() {
            Some("v") => vertices.push(parse_vec3(&mut parts, line_no)?),
            Some("vn") => normals.push(parse_vec3(&mut parts, line_no)?.normalize()),
            Some("f") => {
                let corners = parts
                    .map(|c| parse_corner(c, line_no))
                    .collect::<Result<Vec<_>, String>>()?;
                if corners.len() < 3 {
                    return Err(format!("line {line_no}: a face needs at least 3 corners"));
                }

                for k in 1..corners.len() - 1 {
                    let (a, b, c) = (corners[0], corners[k], corners[k + 1]);
                    let v = [a.0, b.0, c.0];
                    match (a.1, b.1, c.1) {
                        (Some(na), Some(nb), Some(nc)) => triangles.push(Triangle { v, n: [na, nb, nc] }),
                        _ => {
                            missing_normals = true; // filled in below
                            triangles.push(Triangle { v, n: v });
                        }
                    }
                }
            }
            _ => {}
        }
    }


    for (i, t) in triangles.iter().enumerate() {
        if t.v.iter().any(|&v| v >= vertices.len()) {
            return Err(format!("triangle {i}: vertex index out of range ({} vertices)", vertices.len()));
        }
        if !missing_normals && t.n.iter().any(|&n| n >= normals.len()) {
            return Err(format!("triangle {i}: normal index out of range ({} normals)", normals.len()));
        }
    }

    let mut mesh = PolyMesh::new(vertices, normals, triangles, material);
    if missing_normals {
        mesh.set_smooth_normals();
    }
    Ok(mesh)
}


fn parse_vec3<'a>(parts: &mut impl Iterator<Item = &'a str>, line_no: usize) -> Result<Vec3, String> {
    let mut xyz = [0.0f32; 3];
    for c in xyz.iter_mut() {
        let s = parts.next().ok_or_else(|| format!("line {line_no}: expected 3 numbers"))?;
        *c = s.parse().map_err(|_| format!("line {line_no}: bad number '{s}'"))?;
    }
    Ok(Vec3::from_array(xyz))
}


fn parse_corner(s: &str, line_no: usize) -> Result<(usize, Option<usize>), String> {
    let mut fields = s.split('/');
    let v = parse_index(fields.next(), line_no)?
        .ok_or_else(|| format!("line {line_no}: corner '{s}' has no vertex index"))?;
    let _vt = fields.next();
    let n = parse_index(fields.next(), line_no)?;
    Ok((v, n))
}


fn parse_index(field: Option<&str>, line_no: usize) -> Result<Option<usize>, String> {
    match field {
        None | Some("") => Ok(None),
        Some(s) => {
            let i: i64 = s.parse().map_err(|_| format!("line {line_no}: bad index '{s}'"))?;
            if i < 1 {
                return Err(format!("line {line_no}: index {i} not supported (indices start at 1)"));
            }
            Ok(Some(i as usize - 1))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mat() -> Material {
        Material::lambert(Vec3::splat(0.8))
    }

    const TRI: &str = "\
# one triangle, Blender style
o Tri
v 0 0 0
v 1 0 0
v 0 1 0
vn 0 0 1
s 0
f 1//1 2//1 3//1
";

    #[test]
    fn reads_vertices_normals_and_triangle() {
        let m = parse_obj(TRI, mat()).unwrap();
        assert_eq!(m.vertices.len(), 3);
        assert_eq!(m.normals.len(), 1);
        assert_eq!(m.num_triangles(), 1);
        assert_eq!(m.vertices[1], Vec3::X);
    }

    #[test]
    fn indices_become_zero_based() {
        let m = parse_obj(TRI, mat()).unwrap();
        assert_eq!(m.triangles[0], Triangle { v: [0, 1, 2], n: [0, 0, 0] });
    }

    #[test]
    fn full_v_vt_vn_corners_skip_the_texture_index() {
        let text = "v 0 0 0\nv 1 0 0\nv 0 1 0\nvt 0 0\nvt 1 0\nvt 0 1\nvn 0 0 1\nf 1/1/1 2/2/1 3/3/1\n";
        let m = parse_obj(text, mat()).unwrap();
        assert_eq!(m.triangles[0], Triangle { v: [0, 1, 2], n: [0, 0, 0] });
    }

    #[test]
    fn quad_is_split_into_two_triangles() {
        let text = "v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nf 1 2 3 4\n";
        let m = parse_obj(text, mat()).unwrap();
        assert_eq!(m.num_triangles(), 2);
        assert_eq!(m.triangles[0].v, [0, 1, 2]);
        assert_eq!(m.triangles[1].v, [0, 2, 3]);
    }

    #[test]
    fn no_normals_in_file_get_computed() {
        let text = "v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n";
        let m = parse_obj(text, mat()).unwrap();
        assert_eq!(m.normals.len(), 3);
        for n in &m.normals {
            assert!((*n - Vec3::Z).length() < 1e-5);
        }
    }

    #[test]
    fn shared_vertex_keeps_two_normals_from_file() {
        
        let text = "v 0 0 0\nv 1 0 0\nv 0 1 0\nv 0 0 1\nvn 0 0 1\nvn 0 1 0\nf 1//1 2//1 3//1\nf 1//2 4//2 2//2\n";
        let m = parse_obj(text, mat()).unwrap();
        assert_eq!(m.corners(0)[0], m.corners(1)[0]);
        assert_ne!(m.corner_normals(0)[0], m.corner_normals(1)[0]);
    }

    #[test]
    fn normals_are_normalized() {
        let text = "v 0 0 0\nv 1 0 0\nv 0 1 0\nvn 0 0 5\nf 1//1 2//1 3//1\n";
        let m = parse_obj(text, mat()).unwrap();
        assert!((m.normals[0].length() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn index_out_of_range_is_an_error() {
        let text = "v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 9\n";
        assert!(parse_obj(text, mat()).is_err());
    }

    #[test]
    fn bad_number_reports_the_line() {
        let text = "v 0 0 0\nv 1 oops 0\n";
        let err = parse_obj(text, mat()).err().unwrap();
        assert!(err.contains("line 2"), "{err}");
    }
}