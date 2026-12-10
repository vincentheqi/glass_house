
#![allow(dead_code)]

mod camera;
mod film;
mod light;
mod material;
mod plane;
mod ray;
mod render;
mod scene;
mod shape;
mod sphere;
mod transform;
mod polymesh;
mod meshes;
mod obj;
mod optics;
mod texture;

use camera::Camera;
use film::Color;
use glam::{Quat, Vec3};
use light::Light;
use material::Material;
use meshes::cuboid;
use obj::load_obj;
use optics::IOR_GLASS;
use polymesh::PolyMesh;
use plane::Plane;
use render::render;
use scene::Scene;
use sphere::Sphere;
use std::time::Instant;
use texture::Texture;
use transform::Transform;

const WIDTH: u32 = 1024;
const HEIGHT: u32 = 768;
const SAMPLES: u32 = 3;

const EARTH_MAP: &str = "textures/earth-map.jpg";
const UV_GRID: &str = "textures/uv_grid.png";

const EARTH_RADIUS: f32 = 1.8;
const AXIAL_TILT: f32 = 23.4; // degrees



fn earth_transform(spin_deg: f32, tilt_deg: f32) -> Transform {
    let spin = Quat::from_rotation_y(spin_deg.to_radians());
    let tilt = Quat::from_rotation_z(tilt_deg.to_radians());
    Transform::from_parts(Vec3::ZERO, tilt * spin, Vec3::splat(EARTH_RADIUS))
}


fn facing_longitude(longitude_deg: f32) -> f32 {
    -longitude_deg
}



struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 40) as f32 / (1u64 << 24) as f32 // 0..1
    }
    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.next()
    }
}


fn starfield(scene: &mut Scene, count: usize, seed: u64) {
    let mut rng = Lcg(seed);
    for _ in 0..count {
        let center = Vec3::new(rng.range(-34.0, 34.0), rng.range(-26.0, 26.0), rng.range(-80.0, -50.0));
        
        let size = rng.next().powi(3);
        let radius = 0.05 + 0.13 * size;
        let brightness = 0.55 + 0.45 * rng.next();
        let tint = match rng.next() {
            x if x < 0.15 => Color::new(0.75, 0.85, 1.0), // bluish
            x if x < 0.25 => Color::new(1.0, 0.9, 0.75),  // warm
            _ => Color::ONE,
        };
        scene.add(Sphere::new(center, radius, Material::emissive(tint * brightness)));
    }
}



fn scene_uv_grid() -> Scene {
    let mut scene = Scene::new(Color::splat(0.15), Color::splat(0.25));
    let grid = Texture::load_static(UV_GRID);
    scene.add(Sphere::with_transform(earth_transform(0.0, 0.0), Material::textured(grid, Color::ZERO, 1.0)));
    scene.add_light(Light::new(Vec3::new(-4.0, 5.0, 10.0), Color::splat(0.85)));
    scene
}


fn scene_earth_check() -> Scene {
    let mut scene = Scene::new(Color::ZERO, Color::splat(0.25));
    let earth = Texture::load_static(EARTH_MAP);
    scene.add(Sphere::with_transform(earth_transform(0.0, 0.0), Material::textured(earth, Color::ZERO, 1.0)));
    scene.add_light(Light::new(Vec3::new(-4.0, 5.0, 10.0), Color::splat(0.85)));
    scene
}


fn earth_in_space(center_longitude: f32) -> Scene {
    let mut scene = Scene::new(Color::ZERO, Color::splat(0.03)); 
    let earth = Texture::load_static(EARTH_MAP);
    let material = Material::textured(earth, Color::splat(0.25), 40.0); 
    scene.add(Sphere::with_transform(
        earth_transform(facing_longitude(center_longitude), AXIAL_TILT),
        material,
    ));
    starfield(&mut scene, 400, 116);
    scene.add_light(Light::new(Vec3::new(-16.0, 7.0, 26.0), Color::splat(1.1))); 
    scene
}

fn scene_africa_europe() -> Scene { earth_in_space(20.0) }
fn scene_americas() -> Scene { earth_in_space(-75.0) }
fn scene_asia_pacific() -> Scene { earth_in_space(115.0) }


// ---------- Glass tests (final project, step 1) ----------

const SKY: Color = Color::new(0.62, 0.75, 0.92);

/// Floor, a row of colored balls to look at through the glass, and a key light.
fn glass_test_stage() -> Scene {
    let mut scene = Scene::new(SKY, Color::splat(0.15));
    scene.add(Plane::new(Vec3::ZERO, Vec3::Y, Material::lambert(Color::splat(0.7))));
    let colors = [
        Color::new(0.85, 0.15, 0.15),
        Color::new(0.95, 0.6, 0.1),
        Color::new(0.2, 0.7, 0.25),
        Color::new(0.15, 0.4, 0.85),
        Color::new(0.55, 0.2, 0.75),
    ];
    for (i, &c) in colors.iter().enumerate() {
        let x = -3.2 + 1.6 * i as f32;
        scene.add(Sphere::new(Vec3::new(x, 0.6, -4.0), 0.6, Material::blinn_phong(c, Color::splat(0.3), 40.0)));
    }
    scene.add_light(Light::new(Vec3::new(-6.0, 10.0, 8.0), Color::splat(0.9)));
    scene
}

/// A clear glass ball (refraction flips the balls behind it) and a mirror ball.
fn scene_glass_sphere() -> Scene {
    let mut scene = glass_test_stage();
    scene.add(Sphere::new(Vec3::new(-0.6, 1.0, 0.5), 1.0, Material::glass(IOR_GLASS)));
    let chrome = Material::blinn_phong(Color::splat(0.05), Color::ONE, 200.0).with_reflection(0.85);
    scene.add(Sphere::new(Vec3::new(1.9, 0.7, 0.2), 0.7, chrome));
    scene
}

/// A glass slab (a closed box mesh) turned 55°: the balls behind it shift sideways
/// where they are seen through it, and it reflects more at this steeper angle.
/// It sits 1 cm above the floor so its bottom face does not overlap the plane.
fn scene_glass_pane() -> Scene {
    let mut scene = glass_test_stage();
    let pane: PolyMesh = cuboid(Vec3::new(3.0, 1.5, 0.3), Material::glass(IOR_GLASS))
        .with_transform(Transform::new(Vec3::new(0.0, 0.76, 0.0), Vec3::new(0.0, 55.0, 0.0), Vec3::ONE));
    scene.add(pane);
    scene
}

// ---------- The Glass House (block-out from models/build_glass_house.py) ----------

fn load(path: &str, material: Material) -> PolyMesh {
    let mesh = load_obj(path, material).unwrap_or_else(|e| panic!("{e}"));
    println!("loaded {path}: {} triangles", mesh.num_triangles());
    mesh
}

/// The house with a chosen material for the glass panes.
fn glass_house_with(glass: Material) -> Scene {
    let mut scene = Scene::new(SKY, Color::splat(0.25));
    scene.add(load("models/ground.obj", Material::lambert(Color::new(0.30, 0.50, 0.18))));
    scene.add(load("models/brick.obj", Material::blinn_phong(Color::new(0.45, 0.22, 0.20), Color::splat(0.05), 10.0)));
    scene.add(load("models/steel.obj", Material::blinn_phong(Color::splat(0.04), Color::splat(0.3), 30.0)));
    scene.add(load("models/glass.obj", glass));
    // the sun: a point light far away, high and behind the camera's left shoulder
    scene.add_light(Light::new(Vec3::new(-40.0, 60.0, -50.0), Color::splat(1.0)));
    scene
}

fn scene_glass_house() -> Scene {
    glass_house_with(Material::glass(IOR_GLASS))
}

/// "Before": the base renderer from Project 4 could only draw the panes as opaque,
/// tinted, shiny surfaces. Same camera as view 1, for the before/after pair.
fn scene_before_opaque_glass() -> Scene {
    glass_house_with(Material::blinn_phong(Color::new(0.55, 0.68, 0.75), Color::splat(0.4), 80.0))
}

/// The bug: every glass hit counts as "entering", so η is never inverted on the way out.
fn scene_bug_eta_never_inverted() -> Scene {
    let mut scene = scene_glass_house();
    scene.every_hit_enters = true;
    scene
}

// ---------- Hero image ----------

/// Late-afternoon light: warm low sun, cool sky gradient, a soft blue fill from the sky side.
fn scene_hero(sun: Vec3) -> Scene {
    let mut scene = glass_house_with(Material::glass(IOR_GLASS));
    scene.lights.clear();
    scene.ambient = Color::new(0.16, 0.18, 0.22);
    scene.sky = Some((Color::new(0.93, 0.86, 0.76), Color::new(0.30, 0.50, 0.85)));
    scene.add_light(Light::new(sun, Color::new(1.05, 0.90, 0.72)));
    scene.add_light(Light::new(Vec3::new(20.0, 80.0, 40.0), Color::new(0.10, 0.13, 0.20)));
    scene
}

/// Backlit: the sun is low behind the house, so the steel frame throws long shadows
/// across the lawn toward the camera while the clear glass throws none.
fn scene_hero_backlit() -> Scene { scene_hero(Vec3::new(-30.0, 18.0, 70.0)) }

/// One image to render: which scene, where the camera is, and the image size.
/// Shots matched to a photograph use the photo's field of view and aspect ratio.
struct Shot {
    file: &'static str,
    build: fn() -> Scene,
    eye: Vec3,
    target: Vec3,
    vfov: f32, // vertical field of view in degrees
    width: u32,
    height: u32,
}

const REFERENCE_PHOTO_SIZE: (u32, u32) = (1200, 859); // reference/glasshouse_highsmith_2006.jpg

fn main() {
    std::fs::create_dir_all("renders").expect("could not create renders/");

    let (pw, ph) = REFERENCE_PHOTO_SIZE;
    let shots = [
        Shot { file: "renders/glass_test_1_sphere.png", build: scene_glass_sphere,
               eye: Vec3::new(0.0, 2.0, 7.0), target: Vec3::new(0.0, 0.9, 0.0), vfov: 40.0, width: WIDTH, height: HEIGHT },
        Shot { file: "renders/glass_test_2_pane.png", build: scene_glass_pane,
               eye: Vec3::new(0.0, 2.0, 7.0), target: Vec3::new(0.0, 0.9, 0.0), vfov: 40.0, width: WIDTH, height: HEIGHT },
        Shot { file: "renders/house_1_blockout.png", build: scene_glass_house,
               eye: Vec3::new(8.0, 1.6, -22.0), target: Vec3::new(0.3, 2.0, 0.0), vfov: 40.0, width: WIDTH, height: HEIGHT },
        // view 1, matched to the reference photo (camera solved from six house corners)
        Shot { file: "renders/house_2_photo_match.png", build: scene_glass_house,
               eye: Vec3::new(15.246, 1.392, -24.210), target: Vec3::new(8.859, 2.452, -16.588), vfov: 45.96, width: pw, height: ph },
        // view 2: straight-on to the long wall (Staib 2009, CC BY-SA 3.0); camera solved from the house corners
        Shot { file: "renders/house_3_photo_view2.png", build: scene_glass_house,
               eye: Vec3::new(8.616, 2.471, -59.901), target: Vec3::new(7.062, 2.424, -50.023), vfov: 13.65, width: 1257, height: 613 },
        // view 3: close three-quarter view (A. Latina Brown 2018, CC BY-SA 4.0); camera solved from the house corners
        Shot { file: "renders/house_4_photo_view3.png", build: scene_glass_house,
               eye: Vec3::new(29.526, 1.755, -32.914), target: Vec3::new(22.575, 1.639, -25.726), vfov: 16.33, width: 1241, height: 794 },
        // before/after pair and bug/fix pair, all with the view 1 camera
        Shot { file: "renders/house_5_before_opaque_glass.png", build: scene_before_opaque_glass,
               eye: Vec3::new(15.246, 1.392, -24.210), target: Vec3::new(8.859, 2.452, -16.588), vfov: 45.96, width: pw, height: ph },
        Shot { file: "renders/house_6_bug_eta_never_inverted.png", build: scene_bug_eta_never_inverted,
               eye: Vec3::new(15.246, 1.392, -24.210), target: Vec3::new(8.859, 2.452, -16.588), vfov: 45.96, width: pw, height: ph },
        // hero image: 16:9, three-quarter view from the front-left corner, late afternoon, backlit
        Shot { file: "renders/hero_glass_house.png", build: scene_hero_backlit,
               eye: Vec3::new(12.0, 1.55, -19.0), target: Vec3::new(-0.8, 1.9, 0.0), vfov: 34.0, width: 1920, height: 1080 },
    ];

    // `cargo run --release -- house` renders only the shots whose file name contains "house";
    // add `quick` for a half-size, 1-sample preview: `cargo run --release -- house quick`
    let filter = std::env::args().nth(1).unwrap_or_default();
    let quick = std::env::args().any(|a| a == "quick");

    for shot in shots {
        if !shot.file.contains(&filter) {
            continue;
        }
        let (width, height, samples) =
            if quick { (shot.width / 2, shot.height / 2, 1) } else { (shot.width, shot.height, SAMPLES) };
        let aspect = shot.width as f32 / shot.height as f32;
        let camera = Camera::new(shot.eye, shot.target, Vec3::Y, shot.vfov, aspect);
        let scene = (shot.build)();
        let start = Instant::now();
        let film = render(&scene, &camera, width, height, samples);
        film.save_png(shot.file).expect("could not save image");
        println!("saved {} in {:.1}s", shot.file, start.elapsed().as_secs_f32());
    }
}
