use glam::Vec3;
use wgpu::Buffer;

use crate::{game_object::Mesh, vertex::Vertex};

const SIZE: ChunkSize = ChunkSize {
    width: 16,
    lenght: 16,
    height: 32,
};

struct ChunkSize {
    width: u64,
    lenght: u64,
    height: u64,
}

pub struct Chunk {
    origin: Vec3,
    mesh: Option<Mesh>,
}

impl Chunk {
    //
    pub fn new(device: &wgpu::Device) -> Self {
        Self {
            origin: Vec3::ZERO,
            mesh: None,
        }
    }

    pub fn get_size_vertex() -> (u64, u64) {
        let volume = SIZE.width * SIZE.height * SIZE.lenght;
        let max_faces = (volume + 1) / 2 * 6;
        (max_faces * 4, max_faces * 6) // (sommets, indices)
    }

    pub fn rebuild(&mut self, device: &wgpu::Device) {
        let (vertices, indices) = Self::build_chunk(/* tes blocs */);
        self.mesh = (!indices.is_empty()).then(|| Mesh::new(device, &vertices, &indices));
    }
}

impl Chunk {
    pub fn build_chunk() -> (Vec<Vertex>, Vec<u32>) {
        

        (vec![], vec![])
    }
}

impl Chunk {
    pub fn origin(&self) -> Vec3 {
        self.origin
    }

    pub fn mesh(&self) -> &Option<Mesh> {
        &self.mesh
    }
}
