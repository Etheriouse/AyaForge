use std::sync::Arc;

use crate::{
    camera::Camera,
    game_object::{GameObject, Mesh, Transform},
    vertex::Vertex,
};

pub struct Game {
    object: Vec<GameObject>,
    camera: Camera,
}

impl Game {
    pub fn new(device: &wgpu::Device) -> Self {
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

        Self {
            object: vec![GameObject::new(
                Arc::new(Mesh::new(&device, &vertices, &indices)),
                Transform::new(),
            )],
            camera: Camera {},
        }
    }
}

impl Game {
    pub fn objects(&self) -> &[GameObject] {
        &self.object
    }

    pub fn camera(&self) -> &Camera {
        &self.camera
    }
}
