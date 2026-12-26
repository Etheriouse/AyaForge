use std::{sync::Arc, time::Instant, vec};

use glam::{Quat, Vec3};

use crate::{
    chunk::Chunk,
    render::{Camera, Mesh, Object, Transform, Vertex},
    renderer::Renderer,
};

pub struct Game {
    objects_: Vec<Object>,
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
            vertices.extend(corners.map(|position| Vertex {
                position,
                normal,
                uv: [0.0, 1.0],
            }));
            indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
        }

        let (w, h) = renderer.size();

        let maxwell = Arc::new(Mesh::load(&renderer.display, "assets/objects/maxwell.obj"));

        let msh = Arc::new(Mesh::new(&renderer.display, &vertices, &indices));
        Self {
            objects_: vec![
                Object::new(msh.clone(), Transform::new(), "grass"),
                Object::new(
                    msh,
                    Transform {
                        position: Vec3 {
                            x: 2.0,
                            y: 0.0,
                            z: 0.0,
                        },
                        rotation: Quat::IDENTITY,
                        scale: Vec3::ONE,
                    },
                    "grass",
                ),
                Object::new(
                    maxwell,
                    Transform {
                        position: Vec3 {
                            x: -4.0,
                            y: 0.0,
                            z: 0.0,
                        },
                        rotation: Quat::IDENTITY,
                        scale: Vec3::ONE,
                    },
                    "dingus",
                ),
            ],
            _chunks_: vec![Chunk::new()],
            camera: Camera::new(
                60.0,
                w as f32 / h as f32,
                0.1,
                1000.0,
                Vec3::new(160.0, 300.0,480.0),
                Vec3::ZERO,
            ),
            last: Instant::now(),
        }
    }
}

impl Game {
    pub fn objects(&self) -> &[Object] {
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
            obj.transform.rotate(Vec3::Y, delta * 3.0);
        }
    }
}
