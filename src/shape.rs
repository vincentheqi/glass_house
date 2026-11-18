use crate::material::Material;
use crate::ray::Ray;
use crate::transform::Transform;
use glam::{Vec2, Vec3};


#[derive(Debug, Clone, Copy)]
pub struct Hit {
    pub t: f32,              
    pub p: Vec3,             
    pub n: Vec3,             
    pub uv: Vec2, 
    pub material: Material,  
}


pub struct LocalHit {
    pub t: f32,
    pub n: Vec3, 
    pub uv: Vec2, 
}


pub trait Shape {
    fn transform(&self) -> &Transform;
    fn material(&self) -> &Material;
    fn local_hit(&self, local_ray: &Ray, t_min: f32, t_max: f32) -> Option<LocalHit>;

    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Hit> {
        let xf = self.transform();
        let local_ray = ray.transform(xf.inverse());                 
        let local = self.local_hit(&local_ray, t_min, t_max)?;       
        Some(Hit {                                                   
            t: local.t,
            p: ray.at(local.t),
            n: xf.normal_to_world(local.n),
            uv: local.uv,
            material: *self.material(),
        })
    }
}
