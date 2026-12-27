use std::vec;

use glam::{I64Vec3, Vec3};
use glium::{Display, glutin::surface::WindowSurface};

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
    height: 32,
};

pub struct Chunk {
    origin: I64Vec3,
    pub render_content: Option<(Mesh, Transform)>,
    blocks: Vec<Vec<Vec<Block>>>,
}

impl Chunk {
    pub fn new(pos: (i64, i64), seed: u64) -> Self {
        Self {
            origin: I64Vec3::new(pos.0*SIZE.width as i64, 0, pos.1*SIZE.lenght as i64),
            render_content: None,
            blocks: Self::generate(pos, seed),
        }
    }

    pub fn generate(pos: (i64, i64), seed: u64) -> Vec<Vec<Vec<Block>>> {
        let mut content: Vec<Vec<Vec<Block>>> = Vec::new();

        for y in 0..game::SIZE.height as usize {
            content.push(Vec::new());
            for x in 0..game::SIZE.width as usize {
                content[y].push(Vec::new());
                for z in 0..game::SIZE.lenght as usize {
                    if y > 5 {
                        content[y][x].push(Block::new(TypeBlock::Air));
                    }  else {
                        if x == 0 || z == 0 || x == (SIZE.width-1).try_into().unwrap() || z == (SIZE.lenght-1).try_into().unwrap() {
                            content[y][x].push(Block::new(TypeBlock::Sand));

                        } else {
                            content[y][x].push(Block::new(TypeBlock::Grass));
                        }
                    }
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
            self.origin.x as f32*f,
            self.origin.y as f32*f,
            self.origin.z as f32*f,
        ));

        transform.scale(&Vec3::new(f, f, f));

        self.render_content = Some((mesh, transform));
    
    }

    pub fn unbuild_chunk(&mut self) {
        self.render_content = None;
    }

    // load => from disk
    // pub fn load_chunk(&mut self) {}

    // pub fn unload_chunk(&mut self) {}
}

impl Chunk {
    pub fn origin(&self) -> I64Vec3 {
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
