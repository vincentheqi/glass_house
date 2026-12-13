//! Object-space triangle BVH. Median split on the widest centroid axis.
use crate::polymesh::Triangle;
use glam::Vec3;

#[derive(Clone, Copy, Debug)]
pub struct Aabb { pub lo: Vec3, pub hi: Vec3 }
impl Aabb {
    fn union(self, other: Self) -> Self {
        Self { lo: self.lo.min(other.lo), hi: self.hi.max(other.hi) }
    }
    fn triangle(v: &[Vec3], tri: &Triangle) -> Self {
        let [a,b,c] = tri.v.map(|i| v[i]);
        let pad = Vec3::splat(1e-4);
        Self { lo: a.min(b).min(c)-pad, hi: a.max(b).max(c)+pad }
    }
    fn center(self) -> Vec3 { (self.lo + self.hi)*0.5 }
    /// Slab intersection. Handle parallel rays explicitly (no 0 * infinity).
    pub fn entry(self, o: Vec3, d: Vec3, mut near: f32, mut far: f32) -> Option<f32> {
        for axis in 0..3 {
            if d[axis] == 0.0 {
                if o[axis] < self.lo[axis] || o[axis] > self.hi[axis] { return None; }
            } else {
                let a = (self.lo[axis]-o[axis])/d[axis];
                let b = (self.hi[axis]-o[axis])/d[axis];
                near = near.max(a.min(b));
                far = far.min(a.max(b));
                if near > far { return None; }
            }
        }
        Some(near)
    }
}

pub struct Bvh { bounds: Aabb, kind: Node }
enum Node { Leaf(Vec<usize>), Branch(Box<Bvh>, Box<Bvh>) }
impl Bvh {
    pub fn build(vertices: &[Vec3], triangles: &[Triangle]) -> Option<Self> {
        if triangles.is_empty() { return None; }
        let bounds: Vec<_> = triangles.iter().map(|t| Aabb::triangle(vertices,t)).collect();
        let mut indices: Vec<_> = (0..triangles.len()).collect();
        Some(Self::split(&bounds, &mut indices))
    }
    fn split(boxes: &[Aabb], ids: &mut [usize]) -> Self {
        let bounds = ids.iter().map(|&i| boxes[i]).reduce(Aabb::union).unwrap();
        if ids.len() <= 4 { return Self { bounds, kind: Node::Leaf(ids.to_vec()) }; }
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = Vec3::splat(f32::NEG_INFINITY);
        for &i in ids.iter() { let c=boxes[i].center(); lo=lo.min(c); hi=hi.max(c); }
        let e=hi-lo;
        let axis=if e.x>=e.y && e.x>=e.z {0} else if e.y>=e.z {1} else {2};
        ids.sort_unstable_by(|&a,&b| boxes[a].center()[axis].total_cmp(&boxes[b].center()[axis]).then(a.cmp(&b)));
        let mid=ids.len()/2;
        let (left,right)=ids.split_at_mut(mid);
        Self { bounds, kind: Node::Branch(Box::new(Self::split(boxes,left)),Box::new(Self::split(boxes,right))) }
    }
    /// Visit near child first, shrinking the upper bound whenever a closer triangle hits.
    pub fn visit(&self, o: Vec3, d: Vec3, t_min: f32, closest: &mut f32, f: &mut impl FnMut(usize,&mut f32)) {
        if self.bounds.entry(o,d,t_min,*closest).is_none() { return; }
        match &self.kind {
            Node::Leaf(ids) => { for &i in ids { f(i,closest); } }
            Node::Branch(a,b) => {
                let ta=a.bounds.entry(o,d,t_min,*closest);
                let tb=b.bounds.entry(o,d,t_min,*closest);
                match (ta,tb) {
                    (Some(x),Some(y)) if x<=y => { a.visit(o,d,t_min,closest,f); b.visit(o,d,t_min,closest,f); }
                    (Some(_),Some(_)) => { b.visit(o,d,t_min,closest,f); a.visit(o,d,t_min,closest,f); }
                    (Some(_),None) => a.visit(o,d,t_min,closest,f),
                    (None,Some(_)) => b.visit(o,d,t_min,closest,f),
                    _ => {},
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn parallel_and_boundary_rays() {
        let b=Aabb {lo:Vec3::ZERO,hi:Vec3::ONE};
        assert!(b.entry(Vec3::new(0.0,0.5,2.0),-Vec3::Z,0.0,10.0).is_some());
        assert!(b.entry(Vec3::new(-0.1,0.5,2.0),-Vec3::Z,0.0,10.0).is_none());
        assert!(b.entry(Vec3::new(0.5,0.5,2.0),-Vec3::Z,0.0,0.5).is_none());
    }
}
