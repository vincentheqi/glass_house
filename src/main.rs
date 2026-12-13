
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
mod bvh;
mod terrain;
mod noise;

use camera::Camera;
use film::Color;
use glam::Vec3;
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

const UV_GRID: &str = "textures/uv_grid.png";


/// Texture-mapping check (Lecture 13): a labeled UV grid on a sphere. Kept as a test
/// image for the texture work; the grid's numbers show which way u and v run.
fn scene_uv_grid_test() -> Scene {
    let mut scene = Scene::new(Color::splat(0.15), Color::splat(0.25));
    let grid = Texture::load_static(UV_GRID);
    scene.add(Sphere::new(Vec3::ZERO, 1.8, Material::textured(grid, Color::ZERO, 1.0)));
    scene.add_light(Light::new(Vec3::new(-4.0, 5.0, 10.0), Color::splat(0.85)));
    scene
}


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
    let grass = Texture::load_static_tiled("textures/grass.png");
    let brick = Texture::load_static_tiled("textures/brick.png");

    scene.add(terrain::terrain_mesh(
        120.0,
        64,
        Material::textured(grass, Color::ZERO, 1.0).with_variation(0.3),
    ));

    let mut brick_mesh = load(
        "models/brick.obj",
        Material::textured(brick, Color::splat(0.05), 10.0),
    );

    terrain::map_brick(&mut brick_mesh);
    scene.add(brick_mesh);

    scene.add(load(
        "models/steel.obj",
        Material::blinn_phong(Color::splat(0.04), Color::splat(0.3), 30.0),
    ));

    scene.add(load("models/glass.obj", glass));

    // The sun: a point light far away, high and behind the camera's left shoulder.
    scene.add_light(Light::new(
        Vec3::new(-40.0, 60.0, -50.0),
        Color::splat(1.0),
    ));

    scene
}

fn scene_glass_house() -> Scene {
    glass_house_with(Material::glass(IOR_GLASS))
}

/// "Before": the base renderer from Project 4 could only draw the panes as opaque,
/// tinted, shiny surfaces. Same camera as view 1, for the before/after pair.
fn scene_before_opaque_glass() -> Scene {
    glass_house_with(Material::blinn_phong(
        Color::new(0.55, 0.68, 0.75),
        Color::splat(0.4),
        80.0,
    ))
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

    scene.sky = Some((
        Color::new(0.93, 0.86, 0.76),
        Color::new(0.30, 0.50, 0.85),
    ));

    scene.add_light(Light::new(
        sun,
        Color::new(1.05, 0.90, 0.72),
    ));

    scene.add_light(Light::new(
        Vec3::new(20.0, 80.0, 40.0),
        Color::new(0.10, 0.13, 0.20),
    ));

    // Optional front fill for the presentation render.
    // Leave the original lighting available.
    if std::env::args().any(|a| a == "bright") {
        scene.ambient = Color::new(0.24, 0.26, 0.30);

        scene.add_light(Light::new(
            Vec3::new(25.0, 35.0, -40.0),
            Color::new(0.35, 0.38, 0.42),
        ));
    }

    scene
}

/// Backlit: the sun is low behind the house, so the steel frame throws long shadows
/// across the lawn toward the camera while the clear glass throws none.
fn scene_hero_backlit() -> Scene {
    scene_hero(Vec3::new(-30.0, 18.0, 70.0))
}

/// One image to render: which scene, where the camera is, and the image size.
/// Shots matched to a photograph use the photo's field of view and aspect ratio.
struct Shot {
    file: &'static str,
    build: fn() -> Scene,
    eye: Vec3,
    target: Vec3,
    vfov: f32,
    width: u32,
    height: u32,
}

const REFERENCE_PHOTO_SIZE: (u32, u32) = (1200, 859);

fn main() {
    std::fs::create_dir_all("renders")
        .expect("could not create renders/");

    let (pw, ph) = REFERENCE_PHOTO_SIZE;

    let shots = [
        Shot {
            file: "renders/test_uv_grid_sphere.png",
            build: scene_uv_grid_test,
            eye: Vec3::new(0.0, 0.0, 7.0),
            target: Vec3::ZERO,
            vfov: 40.0,
            width: WIDTH,
            height: HEIGHT,
        },
        Shot {
            file: "renders/glass_test_1_sphere.png",
            build: scene_glass_sphere,
            eye: Vec3::new(0.0, 2.0, 7.0),
            target: Vec3::new(0.0, 0.9, 0.0),
            vfov: 40.0,
            width: WIDTH,
            height: HEIGHT,
        },
        Shot {
            file: "renders/glass_test_2_pane.png",
            build: scene_glass_pane,
            eye: Vec3::new(0.0, 2.0, 7.0),
            target: Vec3::new(0.0, 0.9, 0.0),
            vfov: 40.0,
            width: WIDTH,
            height: HEIGHT,
        },
        Shot {
            file: "renders/house_1_blockout.png",
            build: scene_glass_house,
            eye: Vec3::new(8.0, 1.6, -22.0),
            target: Vec3::new(0.3, 2.0, 0.0),
            vfov: 40.0,
            width: WIDTH,
            height: HEIGHT,
        },
        // View 1, matched to the reference photo.
        Shot {
            file: "renders/house_2_photo_match.png",
            build: scene_glass_house,
            eye: Vec3::new(15.246, 1.392, -24.210),
            target: Vec3::new(8.859, 2.452, -16.588),
            vfov: 45.96,
            width: pw,
            height: ph,
        },
        // View 2: straight-on to the long wall.
        // Staib 2009, CC BY-SA 3.0.
        Shot {
            file: "renders/house_3_photo_view2.png",
            build: scene_glass_house,
            eye: Vec3::new(8.616, 2.471, -59.901),
            target: Vec3::new(7.062, 2.424, -50.023),
            vfov: 13.65,
            width: 1257,
            height: 613,
        },
        // View 3: close three-quarter view.
        // A. Latina Brown 2018, CC BY-SA 4.0.
        Shot {
            file: "renders/house_4_photo_view3.png",
            build: scene_glass_house,
            eye: Vec3::new(29.526, 1.755, -32.914),
            target: Vec3::new(22.575, 1.639, -25.726),
            vfov: 16.33,
            width: 1241,
            height: 794,
        },
        // Before/after pair using the view 1 camera.
        Shot {
            file: "renders/house_5_before_opaque_glass.png",
            build: scene_before_opaque_glass,
            eye: Vec3::new(15.246, 1.392, -24.210),
            target: Vec3::new(8.859, 2.452, -16.588),
            vfov: 45.96,
            width: pw,
            height: ph,
        },
        // Bug/fix pair using the view 1 camera.
        Shot {
            file: "renders/house_6_bug_eta_never_inverted.png",
            build: scene_bug_eta_never_inverted,
            eye: Vec3::new(15.246, 1.392, -24.210),
            target: Vec3::new(8.859, 2.452, -16.588),
            vfov: 45.96,
            width: pw,
            height: ph,
        },
        // Hero image: 16:9, three-quarter view, late-afternoon lighting.
        Shot {
            file: "renders/hero_glass_house.png",
            build: scene_hero_backlit,
            eye: Vec3::new(12.0, 1.55, -19.0),
            target: Vec3::new(-0.8, 1.9, 0.0),
            vfov: 34.0,
            width: 1920,
            height: 1080,
        },
    ];

    // Rendering quality options:
    // tiny: low-resolution benchmark, 1 sample per pixel
    // quick: half-resolution preview, 1 sample per pixel
    // smooth-preview: half-resolution, 16 samples per pixel
    // smooth: full resolution, 16 samples per pixel
    // default: full resolution, 9 samples per pixel

    let filter = std::env::args().nth(1).unwrap_or_default();
    let quick = std::env::args().any(|a| a == "quick");
    let tiny = std::env::args().any(|a| a == "tiny");
    let smooth = std::env::args().any(|a| a == "smooth");
    let smooth_preview = std::env::args().any(|a| a == "smooth-preview");

    let output_dir = std::env::var("GLASS_HOUSE_OUTPUT_DIR")
        .unwrap_or_else(|_| "renders".into());

    std::fs::create_dir_all(&output_dir)
        .expect("could not create output directory");

    for shot in shots {
        if !shot.file.contains(&filter) {
            continue;
        }

        let (width, height, samples) =
            if tiny {
                (shot.width / 8, shot.height / 8, 1)
            } else if quick {
                (shot.width / 2, shot.height / 2, 1)
            } else if smooth_preview {
                (shot.width / 2, shot.height / 2, 4)
            } else if smooth {
                (shot.width, shot.height, 4)
            } else {
                (shot.width, shot.height, SAMPLES)
            };

        println!(
            "rendering {width}x{height}, {} samples per pixel",
            samples * samples
        );

        let aspect = shot.width as f32 / shot.height as f32;

        let camera = Camera::new(
            shot.eye,
            shot.target,
            Vec3::Y,
            shot.vfov,
            aspect,
        );

        let scene = (shot.build)();

        let start = Instant::now();

        let film = render(
            &scene,
            &camera,
            width,
            height,
            samples,
        );

        let file = std::path::Path::new(&output_dir)
            .join(
                std::path::Path::new(shot.file)
                    .file_name()
                    .unwrap()
            );

        film.save_png(&file)
            .expect("could not save image");

        println!(
            "saved {} in {:.1}s",
            file.display(),
            start.elapsed().as_secs_f32()
        );
    }
}
