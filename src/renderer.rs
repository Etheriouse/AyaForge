use std::{fs, sync::Arc};

use glam::Vec3;
use glium::{Display, Surface, glutin::surface::WindowSurface, uniform, uniforms};
use winit::window::Window;

use crate::{camera::Camera, chunk::Chunk, game_object::GameObject};

pub struct Renderer {
    window: Arc<Window>,
    pub display: Arc<Display<WindowSurface>>,
    shaders: glium::Program,
    t: f32,
}

impl Renderer {
    pub async fn new(
        window: Arc<Window>,
        display: Arc<Display<WindowSurface>>,
        max_chunk: usize,
    ) -> Self {
        let vertex = fs::read_to_string("src/shaders/vertex.glsl")
            .expect("Error during load of vertex shader");
        let fragment = fs::read_to_string("src/shaders/fragment.glsl")
            .expect("Error during load of vertex shader");
        let shaders = glium::Program::from_source(display.as_ref(), &vertex, &fragment, None)
            .expect("Error during load shaders");

        Self {
            window,
            display,
            shaders,
            t: 0.0,
        }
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

    pub fn render(&mut self, chunks: &[Chunk], objects: &[GameObject], camera: &Camera) {
        self.t += 0.02;
        let mut target = self.display.draw();
        target.clear_color_and_depth((0.0, 0.0, 0.0, 1.0), 1.0);

        let light = [2.0, 2.0, -0.5f32];

        let params = glium::DrawParameters {
            depth: glium::Depth {
                test: glium::draw_parameters::DepthTest::IfLess,
                write: true,
                ..Default::default()
            },
            backface_culling: glium::draw_parameters::BackfaceCullingMode::CullClockwise,
            ..Default::default()
        };

        for obj in objects {
            let mesh = &obj.mesh;
            target
                .draw(
                    &mesh.vertices,
                    &mesh.indices,
                    &self.shaders,
                    &uniform! {model: obj.transform.matrix().to_cols_array_2d(), camera: camera.matrix().to_cols_array_2d(), u_light: light },
                    &params,
                )
                .unwrap()
        }

        let _ = target.finish();
    }
}
