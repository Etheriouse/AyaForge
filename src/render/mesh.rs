use glium::{Display, IndexBuffer, VertexBuffer, glutin::surface::WindowSurface};

use crate::render::vertex::Vertex;



pub struct Mesh {
    pub vertices: VertexBuffer<Vertex>,
    pub indices: IndexBuffer<u32>,
}

impl Mesh {
    pub fn new(display: &Display<WindowSurface>, vertices: &[Vertex], indices: &[u32]) -> Self {

        Self {
            vertices: VertexBuffer::new(display, vertices).unwrap(),
            indices: IndexBuffer::new(display, glium::index::PrimitiveType::TrianglesList, indices).unwrap(),
        }
    }
}
