use std::{
    fs, io,
    path::{Path, PathBuf},
    println,
    sync::{Arc, Mutex},
};

use glam::{Mat4, Vec3, Vec4};
use glium::{
    Display, Surface,
    framebuffer::SimpleFrameBuffer,
    glutin::surface::WindowSurface,
    texture::DepthTexture2d,
    uniform,
    uniforms::{MagnifySamplerFilter, MinifySamplerFilter},
};
use winit::window::Window;

use crate::{
    game::{self, Game},
    texturemanager::TextureManager,
};

pub struct Renderer {
    _window: Arc<Window>,
    pub display: Arc<Display<WindowSurface>>,
    pub textures: Arc<Mutex<TextureManager>>,
    shaders: glium::Program,
    shadow_shaders: glium::Program,
    shadow_map: DepthTexture2d,
}

impl Renderer {
    pub async fn new(
        window: Arc<Window>,
        display: Arc<Display<WindowSurface>>,
        textures: Arc<Mutex<TextureManager>>,
    ) -> Self {
        let vertex = fs::read_to_string("src/shaders/vertex.glsl")
            .expect("Error during load of vertex shader");
        let fragment = fs::read_to_string("src/shaders/fragment.glsl")
            .expect("Error during load of fragment shader");
        let shaders = glium::Program::from_source(display.as_ref(), &vertex, &fragment, None)
            .expect("Error during load shaders");

        let shadow_vertex = fs::read_to_string("src/shaders/shadow_vertex.glsl")
            .expect("Error during load of shadow vertex shader");
        let shadow_fragment = fs::read_to_string("src/shaders/shadow_fragment.glsl")
            .expect("Error during load of shadow fragment shader");
        let shadow_shaders =
            glium::Program::from_source(display.as_ref(), &shadow_vertex, &shadow_fragment, None)
                .expect("Error during load shadow shaders");

        let mut files = Vec::new();
        Self::list_files(Path::new("assets"), &mut files)
            .expect("error during getting name file assets");
        {
            let mut tex = textures.lock().unwrap();
            for asset in &files {
                let ext = asset.extension().and_then(|e| e.to_str());
                if !matches!(ext, Some("png" | "jpg" | "jpeg")) {
                    continue;
                }
                let Some(name) = asset.file_stem().and_then(|s| s.to_str()) else {
                    continue;
                };
                let path = asset.to_string_lossy();
                tex.register(&display, name, &path);
            }
            println!("{:?}", tex);
        }

        let shadow_map = DepthTexture2d::empty(display.as_ref(), 4096, 4096).unwrap();

        Self {
            _window: window,
            display,
            textures,
            shaders,
            shadow_map,
            shadow_shaders,
        }
    }

    fn list_files(dir: &Path, files: &mut Vec<PathBuf>) -> io::Result<()> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();

            if entry.file_type()?.is_dir() {
                Self::list_files(&path, files)?;
            } else {
                files.push(path);
            }
        }
        Ok(())
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.display.resize((width, height));
    }

    pub fn size(&self) -> (u32, u32) {
        self.display.get_framebuffer_dimensions()
    }

    pub fn render(&mut self, game: &mut Game) {
        let objects = game.objects();
        let chunks = game.chunks();
        let camera = game.camera();
        let mut target = self.display.draw();

        let params = glium::DrawParameters {
            depth: glium::Depth {
                test: glium::draw_parameters::DepthTest::IfLess,
                write: true,
                ..Default::default()
            },
            backface_culling: glium::draw_parameters::BackfaceCullingMode::CullClockwise,

            ..Default::default()
        };

        let sun_dir = game.sun_dir();

        let ciel = couleur_ciel(sun_dir.y);
        target.clear_color_and_depth((ciel.x, ciel.y, ciel.z, 1.0), 1.0);

        let h = game::SIZE.height as f32;
        let center = Vec3::new(
            (camera.pos.x / 16.0).floor() * 16.0,
            h / 2.0,
            (camera.pos.z / 16.0).floor() * 16.0,
        );

        let d = 300.0 + h / 2.0; // demi-largeur de la boîte
        let dist = d * 2.0; // recul du soleil

        let sun_proj = glam::camera::rh::proj::opengl::orthographic(-d, d, -d, d, 1.0, dist * 2.0);
        let sun_view =
            glam::camera::rh::view::look_at_mat4(center + sun_dir * dist, center, Vec3::Y);
        let jour = (sun_dir.y * 4.0).clamp(0.0, 1.0); // uniform "jour"

        let light_mat = sun_proj * sun_view;
        let light_vp = light_mat.to_cols_array_2d();
        let sun_frustum = Frustum::new(light_mat);
        {
            let mut fb =
                SimpleFrameBuffer::depth_only(self.display.as_ref(), &self.shadow_map).unwrap();
            fb.clear_depth(1.0);

            for (_, chunk) in chunks {
                if let Some((mesh, trans)) = chunk.vertex() {
                    let model = trans.matrix();
                    let a = model.transform_point3(chunk.min);
                    let b = model.transform_point3(chunk.max);

                    if !sun_frustum.contains_box(a.min(b), a.max(b)) {
                        continue;
                    }
                    fb.draw(
                        &mesh.vertices,
                        &mesh.indices,
                        &self.shadow_shaders,
                        &uniform! {model: trans.matrix().to_cols_array_2d(), light_vp: light_vp },
                        &params,
                    )
                    .unwrap();
                }
            }
        }

        let (proj, view) = camera.matrix();
        let frustum = Frustum::new(proj * view); // une fois par frame

        {
            let manager = self.textures.lock().unwrap();
            for obj in objects {
                let mesh = &obj.mesh;
                if let Some(tex) = manager.get(&obj.id) {
                    target
                    .draw(
                        &mesh.vertices,
                        &mesh.indices,
                        &self.shaders,
                        &uniform! {model: obj.transform.matrix().to_cols_array_2d(), proj: proj.to_cols_array_2d(), view: view.to_cols_array_2d(), u_light: sun_dir.to_array(), tex: tex },
                        &params,
                    )
                    .unwrap()
                }
            }

            for (_, chunk) in chunks {
                if let Some((mesh, trans)) = chunk.vertex() {
                    let model = trans.matrix();
                    let a = model.transform_point3(chunk.min);
                    let b = model.transform_point3(chunk.max);

                    if !frustum.contains_box(a.min(b), a.max(b)) {
                        continue;
                    }
                    // println!("chunk : {} indices, atlas : {}", mesh.indices.len(), manager.get("atlas").is_some());
                    if let Some(tex) = manager.get("atlas") {
                        let sample = tex
                            .sampled()
                            .magnify_filter(MagnifySamplerFilter::Nearest)
                            .minify_filter(MinifySamplerFilter::Nearest);
                        let shadow_map = self
                            .shadow_map
                            .sampled()
                            .magnify_filter(MagnifySamplerFilter::Nearest)
                            .minify_filter(MinifySamplerFilter::Nearest)
                            .wrap_function(glium::uniforms::SamplerWrapFunction::Clamp);

                        let uniforms = uniform! {model: trans.matrix().to_cols_array_2d(), proj: proj.to_cols_array_2d(), view: view.to_cols_array_2d(), u_light: sun_dir.to_array(), tex: sample, shadow_map: shadow_map, light_vp: light_vp, shadow_bias: 0.5 / (dist * 2.0), jour: jour};

                        target
                            .draw(
                                &mesh.vertices,
                                &mesh.indices,
                                &self.shaders,
                                &uniforms,
                                &params,
                            )
                            .unwrap();
                    }
                }
            }

            // println!("chunk draw with {} without {}", with, out);
        }
        let _ = target.finish();
    }
}

pub struct Frustum {
    planes: [Vec4; 6],
}

impl Frustum {
    pub fn new(view_proj: Mat4) -> Self {
        let (r0, r1, r2, r3) = (
            view_proj.row(0),
            view_proj.row(1),
            view_proj.row(2),
            view_proj.row(3),
        );
        Self {
            planes: [
                r3 + r0,
                r3 - r0, // gauche, droite
                r3 + r1,
                r3 - r1, // bas, haut
                r3 + r2,
                r3 - r2, // near, far
            ],
        }
    }

    /// Boîte alignée sur les axes, de `min` à `max`
    pub fn contains_box(&self, min: Vec3, max: Vec3) -> bool {
        self.planes.iter().all(|p| {
            // le coin le plus avancé dans la direction du plan
            let corner = Vec3::new(
                if p.x >= 0.0 { max.x } else { min.x },
                if p.y >= 0.0 { max.y } else { min.y },
                if p.z >= 0.0 { max.z } else { min.z },
            );
            p.truncate().dot(corner) + p.w >= 0.0
        })
    }
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn couleur_ciel(sun_y: f32) -> Vec3 {
    let nuit = Vec3::new(0.02, 0.02, 0.04);
    let bleu = Vec3::new(0.45, 0.7, 1.0);
    let orange = Vec3::new(1.0, 0.55, 0.2);

    let jour = smoothstep(-0.15, 0.25, sun_y);
    // 1.0 quand le soleil est à l'horizon, 0.0 quand il en est loin
    let crepuscule = 1.0 - smoothstep(0.0, 0.35, sun_y.abs());

    nuit.lerp(bleu, jour).lerp(orange, crepuscule)
}
