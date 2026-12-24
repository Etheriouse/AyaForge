use std::{sync::Arc, vec};

use glam::Vec3;

use crate::{
    camera::Camera, chunk::Chunk, game_object::{GameObject, Transform}, mesh::Mesh, renderer::Renderer, vertex::Vertex,
};

pub struct Game {
    objects_: Vec<GameObject>,
    chunks_: Vec<Chunk>,
    pub camera: Camera,
}

impl Game {
    pub fn new(renderer: &Renderer, nb_chunks: u64) -> Self {
        let mut vertices = Vec::new();
        let indices = vec![0, 1, 2, 3, 1, 2];

        vertices.push(Vertex {
            position: [-0.5, -0.5, 0.0],
        });
        vertices.push(Vertex {
            position: [-0.5, 0.5, 0.0],
        });
        vertices.push(Vertex {
            position: [0.5, -0.5, 0.0],
        });

        vertices.push(Vertex {
            position: [0.5, 0.5, 0.0],
        });

        let (w, h) = renderer.size();

        Self {
            objects_: vec![GameObject::new(
                Arc::new(Mesh::new(&vertices, &indices)),
                Transform::new(),
            )],
            chunks_: vec![Chunk::new()],
            camera: Camera::new(
                60.0,
                w as f32 / h as f32,
                0.1,
                100.0,
                Vec3::new(1.0, 1.0, 3.0),
                Vec3::ZERO,
            )
        }
    }
}

impl Game {
    pub fn objects(&self) -> &[GameObject] {
        &self.objects_
    }

    pub fn chunks(&self) -> &[Chunk] {
        &self.chunks_
    }
}
