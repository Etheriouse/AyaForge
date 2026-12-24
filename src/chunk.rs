use glam::Vec3;

use crate::{mesh::Mesh, vertex::Vertex};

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
    pub fn new() -> Self {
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
