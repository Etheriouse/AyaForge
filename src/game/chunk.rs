use std::vec;

use glam::{I64Vec3, Vec3};
use glium::{Display, glutin::surface::WindowSurface};
use noise::{Fbm, NoiseFn, Perlin};

use crate::{
    game::{self, Block, TypeBlock},
    render::{Mesh, Transform, Vertex},
};

pub struct ChunkSize {
    pub width: u64,
    pub lenght: u64,
    pub height: u64,
}

pub const SIZE: ChunkSize = ChunkSize {
    width: 16,
    lenght: 16,
    height: 128,
};

const SX: usize = 16;
const SY: usize = 128;
const SZ: usize = 16;

pub struct Chunk {
    origin: I64Vec3,
    pub render_content: Option<(Mesh, Transform)>,
    blocks: Vec<Vec<Vec<Block>>>,

    pub min: Vec3,
    pub max: Vec3,
}

impl Chunk {
    pub fn new(pos: (i64, i64), noise: &Fbm<Perlin>, seed: u64) -> Self {
        Self {
            origin: I64Vec3::new(pos.0 * SIZE.width as i64, 0, pos.1 * SIZE.lenght as i64),
            render_content: None,
            blocks: Self::generate(pos, noise, seed),
            max: Vec3::ZERO,
            min: Vec3::ZERO,
        }
    }

    pub fn generate(pos: (i64, i64), noise: &Fbm<Perlin>, _seed: u64) -> Vec<Vec<Vec<Block>>> {
        let mut content =
            vec![
                vec![vec![Block::new(TypeBlock::Air); SIZE.lenght as usize]; SIZE.width as usize];
                SIZE.height as usize
            ];

        let (cx, cz) = pos;

        for x in 0..game::SIZE.width as usize {
            for z in 0..game::SIZE.lenght as usize {
                let wx = cx * SX as i64 + x as i64;
                let wz = cz * SZ as i64 + z as i64;
                let n = noise.get([wx as f64 * 0.01, wz as f64 * 0.01]);
                let h = (64.0 + n * 30.0).clamp(1.0, (SY - 1) as f64) as usize;

                for y in 0..=h {
                    content[y][x][z] = if y == h {
                        Block::new(TypeBlock::Grass)
                    } else if y + 4 > h {
                        Block::new(TypeBlock::Dirt)
                    } else {
                        Block::new(TypeBlock::Stone)
                    };
                }
            }
        }

        content
    }
}

impl Chunk {
    // build => for mesh
    pub fn build_chunk(
        &mut self,
        display: &Display<WindowSurface>,
        vertices: &[Vertex],
        indices: &[u32],
    ) {
        let mesh = Mesh::new(display, vertices, indices);
        let mut transform = Transform::new();

        let f = 5.0;

        transform.translate(&Vec3::new(
            self.origin.x as f32 * f,
            self.origin.y as f32 * f,
            self.origin.z as f32 * f,
        ));

        transform.scale(&Vec3::new(f, f, f));

        let (min, max) = vertices.iter().fold(
            (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
            |(min, max), v| {
                let p = Vec3::from_array(v.position);
                (min.min(p), max.max(p))
            },
        );
        self.max = max;
        self.min = min;

        self.render_content = Some((mesh, transform));
    }

    pub fn _unbuild_chunk(&mut self) {
        self.render_content = None;
    }

    // load => from disk
    // pub fn load_chunk(&mut self) {}

    // pub fn unload_chunk(&mut self) {}
}

impl Chunk {
    pub fn _origin(&self) -> I64Vec3 {
        self.origin
    }

    pub fn vertex(&self) -> Option<&(Mesh, Transform)> {
        if let Some(rc) = &self.render_content {
            Some(&rc)
        } else {
            None
        }
    }

    pub fn blocks(&self) -> &Vec<Vec<Vec<Block>>> {
        &self.blocks
    }
}
