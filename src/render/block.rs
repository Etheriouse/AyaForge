use glam::I64Vec3;

use crate::{
    game::{Block, TypeBlock},
    render::Vertex,
};

pub const ATLAS_COLS: u32 = 5;
pub const ATLAS_ROWS: u32 = 5;

impl Block {
    pub fn mesh(&self, dirs: &[I64Vec3]) -> (Vec<Vertex>, Vec<u32>) {
        let mut vertices = Vec::new();
        let mut indices = Vec::new();

        if matches!(self.type_block, TypeBlock::Air) {
            return (vertices, indices);
        }

        for &dir in dirs {
            let corners: [[f32; 3]; 4] = if self.type_block == TypeBlock::Water {
                match (dir.x, dir.y, dir.z) {
                    (1, 0, 0) => [[1., 0., 1.], [1., 0., 0.], [1., 0.85, 0.], [1., 0.85, 1.]],
                    (-1, 0, 0) => [[0., 0., 0.], [0., 0., 1.], [0., 0.85, 1.], [0., 0.85, 0.]],
                    (0, 1, 0) => [
                        [0., 0.85, 1.],
                        [1., 0.85, 1.],
                        [1., 0.85, 0.],
                        [0., 0.85, 0.],
                    ],
                    (0, -1, 0) => [[0., 0., 0.], [1., 0., 0.], [1., 0., 1.], [0., 0., 1.]],
                    (0, 0, 1) => [[0., 0., 1.], [1., 0., 1.], [1., 0.85, 1.], [0., 0.85, 1.]],
                    (0, 0, -1) => [[1., 0., 0.], [0., 0., 0.], [0., 0.85, 0.], [1., 0.85, 0.]],
                    _ => continue,
                }
            } else {
                match (dir.x, dir.y, dir.z) {
                    (1, 0, 0) => [[1., 0., 1.], [1., 0., 0.], [1., 1., 0.], [1., 1., 1.]],
                    (-1, 0, 0) => [[0., 0., 0.], [0., 0., 1.], [0., 1., 1.], [0., 1., 0.]],
                    (0, 1, 0) => [[0., 1., 1.], [1., 1., 1.], [1., 1., 0.], [0., 1., 0.]],
                    (0, -1, 0) => [[0., 0., 0.], [1., 0., 0.], [1., 0., 1.], [0., 0., 1.]],
                    (0, 0, 1) => [[0., 0., 1.], [1., 0., 1.], [1., 1., 1.], [0., 1., 1.]],
                    (0, 0, -1) => [[1., 0., 0.], [0., 0., 0.], [0., 1., 0.], [1., 1., 0.]],
                    _ => continue,
                }
            };

            // à adapter selon self.type_block et dir
            let uvs: [[f32; 2]; 4] = Self::tile_uvs(self.tile(dir));

            let base = vertices.len() as u32;
            let normal = [dir.x as f32, dir.y as f32, dir.z as f32];

            for (position, uv) in corners.into_iter().zip(uvs) {
                vertices.push(Vertex {
                    position,
                    normal,
                    uv,
                    ao: 1.0,
                });
            }
            indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
        }

        (vertices, indices)
    }

    fn tile(&self, dir: I64Vec3) -> (u32, u32) {
        match (&self.type_block, dir) {
            (TypeBlock::Grass, I64Vec3::Y) => (0, 0),
            (TypeBlock::Grass, I64Vec3::NEG_Y) => (0, 2),
            (TypeBlock::Grass, _) => (0, 1),

            (TypeBlock::Dirt, _) => (0, 2),
            (TypeBlock::Gravel, _) => (1, 4),

            (TypeBlock::Log, I64Vec3::Y | I64Vec3::NEG_Y) => (0, 4),
            (TypeBlock::Log, _) => (0, 3),

            (TypeBlock::Stone, _) => (1, 0),
            (TypeBlock::Sand, _) => (1, 1),
            (TypeBlock::Leave, _) => (1, 2),
            (TypeBlock::Water, _) => (1, 3),

            (TypeBlock::Air, _) => (0, 0),
        }
    }

    pub fn tile_uvs((col, row): (u32, u32)) -> [[f32; 2]; 4] {
        let (w, h) = (1.0 / ATLAS_COLS as f32, 1.0 / ATLAS_ROWS as f32);
        let (u0, v0) = (col as f32 * w, row as f32 * h);
        let (u1, v1) = (u0 + w, v0 + h);

        [[u0, v0], [u1, v0], [u1, v1], [u0, v1]]
    }
}
