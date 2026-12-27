use std::{
    collections::HashMap,
    fs, io,
    path::{Path, PathBuf},
    println,
    sync::{Arc, Mutex},
};

use glam::{Mat4, Vec3, Vec4};
use glium::{
    Display, Surface,
    glutin::surface::WindowSurface,
    uniform,
    uniforms::{MagnifySamplerFilter, MinifySamplerFilter},
};
use winit::window::Window;

use crate::{
    game::{self, Chunk},
    render::{Camera, Object},
    texturemanager::TextureManager,
};

pub struct Renderer {
    _window: Arc<Window>,
    pub display: Arc<Display<WindowSurface>>,
    pub textures: Arc<Mutex<TextureManager>>,
    shaders: glium::Program,
    t: f32,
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
            .expect("Error during load of vertex shader");
        let shaders = glium::Program::from_source(display.as_ref(), &vertex, &fragment, None)
            .expect("Error during load shaders");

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

        Self {
            _window: window,
            display,
            textures,
            shaders,
            t: 0.0,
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

    pub fn render(
        &mut self,
        objects: &[Object],
        chunks: &HashMap<(i64, i64), Chunk>,
        camera: &Camera,
    ) {
        self.t += 0.02;
        let mut target = self.display.draw();
        target.clear_color_and_depth((0.01, 0.01, 0.01, 1.0), 1.0);

        let light = [2000.0, 2000.0, -50.5f32];

        let params = glium::DrawParameters {
            depth: glium::Depth {
                test: glium::draw_parameters::DepthTest::IfLess,
                write: true,
                ..Default::default()
            },
            backface_culling: glium::draw_parameters::BackfaceCullingMode::CullClockwise,

            ..Default::default()
        };

        let (proj, view) = camera.matrix();
        let frustum = Frustum::new(proj * view); // une fois par frame

        let size = Vec3::new(
            game::SIZE.width as f32,
            game::SIZE.height as f32,
            game::SIZE.lenght as f32,
        );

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
                        &uniform! {model: obj.transform.matrix().to_cols_array_2d(), proj: proj.to_cols_array_2d(), view: view.to_cols_array_2d(), u_light: light, tex: tex },
                        &params,
                    )
                    .unwrap()
                }
            }

            let (mut with, mut out) = (0, 0);

            for (pos, chunk) in chunks {
                if let Some((mesh, trans)) = chunk.vertex() {
                    let model = trans.matrix();
                    let a = model.transform_point3(chunk.min);
                    let b = model.transform_point3(chunk.max);

                    if !frustum.contains_box(a.min(b), a.max(b)) {
                        out+=1;
                        continue;
                    }
                    with += 1;
                    if let Some(tex) = manager.get("atlas") {
                        let sample = tex
                            .sampled()
                            .magnify_filter(MagnifySamplerFilter::Nearest)
                            .minify_filter(MinifySamplerFilter::Nearest);
                        target.draw(
                                &mesh.vertices,
                                &mesh.indices,
                                &self.shaders,
                                &uniform! {model: trans.matrix().to_cols_array_2d(), proj: proj.to_cols_array_2d(), view: view.to_cols_array_2d(), u_light: light, tex: sample},
                                &params,
                            ).unwrap();
                    }
                }
            }

            println!("chunk draw with {} without {}", with, out);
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
