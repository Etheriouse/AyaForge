use std::{sync::Arc, time::Instant, vec};

use glam::Vec3;

use crate::{
    camera::Camera,
    chunk::Chunk,
    game_object::{GameObject, Transform},
    mesh::Mesh,
    renderer::Renderer,
    vertex::Vertex,
};

pub struct Game {
    objects_: Vec<GameObject>,
    _chunks_: Vec<Chunk>,
    pub camera: Camera,

    last: Instant,
}

impl Game {
    pub fn new(renderer: &Renderer, _nb_chunks: u64) -> Self {
        let faces: [([f32; 3], [[f32; 3]; 4]); 6] = [
            (
                [0.0, 0.0, 1.0],
                [
                    [-0.5, -0.5, 0.5],
                    [0.5, -0.5, 0.5],
                    [0.5, 0.5, 0.5],
                    [-0.5, 0.5, 0.5],
                ],
            ), // avant
            (
                [0.0, 0.0, -1.0],
                [
                    [0.5, -0.5, -0.5],
                    [-0.5, -0.5, -0.5],
                    [-0.5, 0.5, -0.5],
                    [0.5, 0.5, -0.5],
                ],
            ), // arrière
            (
                [1.0, 0.0, 0.0],
                [
                    [0.5, -0.5, 0.5],
                    [0.5, -0.5, -0.5],
                    [0.5, 0.5, -0.5],
                    [0.5, 0.5, 0.5],
                ],
            ), // droite
            (
                [-1.0, 0.0, 0.0],
                [
                    [-0.5, -0.5, -0.5],
                    [-0.5, -0.5, 0.5],
                    [-0.5, 0.5, 0.5],
                    [-0.5, 0.5, -0.5],
                ],
            ), // gauche
            (
                [0.0, 1.0, 0.0],
                [
                    [-0.5, 0.5, 0.5],
                    [0.5, 0.5, 0.5],
                    [0.5, 0.5, -0.5],
                    [-0.5, 0.5, -0.5],
                ],
            ), // haut
            (
                [0.0, -1.0, 0.0],
                [
                    [-0.5, -0.5, -0.5],
                    [0.5, -0.5, -0.5],
                    [0.5, -0.5, 0.5],
                    [-0.5, -0.5, 0.5],
                ],
            ), // bas
        ];

        let mut vertices = Vec::new();
        let mut indices: Vec<u32> = Vec::new();

        for (normal, corners) in faces {
            let base = vertices.len() as u32;
            vertices.extend(corners.map(|position| Vertex { position, normal }));
            indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
        }

        let (w, h) = renderer.size();

        Self {
            objects_: vec![GameObject::new(
                Arc::new(Mesh::new(&renderer.display, &vertices, &indices)),
                Transform::new(),
            )],
            _chunks_: vec![Chunk::new()],
            camera: Camera::new(
                60.0,
                w as f32 / h as f32,
                0.1,
                100.0,
                Vec3::new(1.0, 1.0, 3.0),
                Vec3::ZERO,
            ),
            last: Instant::now()
        }
    }
}

impl Game {
    pub fn objects(&self) -> &[GameObject] {
        &self.objects_
    }

    pub fn _chunks(&self) -> &[Chunk] {
        &self._chunks_
    }

    pub fn camera(&self) -> &Camera {
        &self.camera
    }
}

impl Game {
    pub fn update(&mut self) {

        let delta = self.last.elapsed().as_secs_f32();
        self.last = Instant::now();

        for obj in &mut self.objects_ {
            obj.transform.rotate(Vec3::Y, delta*1.0);
        }
    }
}
