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
            indices: IndexBuffer::new(display, glium::index::PrimitiveType::TrianglesList, indices)
                .unwrap(),
        }
    }

    pub fn _load(display: &Display<WindowSurface>, path: &str) -> Self {
        let mut vertices = Vec::new();
        let mut indices = Vec::new();

        let (models, _mat) = tobj::load_obj(path, &tobj::GPU_LOAD_OPTIONS)
            .expect("Error during loading of obj file");

        for model in models {
            let mesh = model.mesh;
            let base = vertices.len() as u32;

            vertices.extend((0..mesh.positions.len() / 3).map(|i| Vertex {
                position: [
                    mesh.positions[3 * i],
                    mesh.positions[3 * i + 1],
                    mesh.positions[3 * i + 2],
                ],
                uv: if mesh.texcoords.is_empty() {
                    [0.0, 0.0]
                } else {
                    [mesh.texcoords[2 * i], mesh.texcoords[2 * i + 1]]
                },
                normal: if mesh.normals.is_empty() {
                    [0.0, 1.0, 0.0]
                } else {
                    [
                        mesh.normals[3 * i],
                        mesh.normals[3 * i + 1],
                        mesh.normals[3 * i + 2],
                    ]
                },
                ao: 1.0,
            }));
            indices.extend(mesh.indices.iter().map(|i| i + base));
        }

        Self {
            vertices: VertexBuffer::new(display, &vertices).unwrap(),
            indices: IndexBuffer::new(
                display,
                glium::index::PrimitiveType::TrianglesList,
                &indices,
            )
            .unwrap(),
        }
    }
}
