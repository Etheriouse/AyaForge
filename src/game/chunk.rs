use std::vec;

use glam::{I64Vec3, Vec3, vec3};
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
    width: 19,
    lenght: 19,
    height: 256,
};

const CASES: i64 = (SIZE.width - 3) as i64;

const SX: usize = 19;
const SY: usize = 256;
const SZ: usize = 19;

const RAYON: i64 = 2; // débordement maximal du feuillage

pub struct Chunk {
    origin: I64Vec3,
    pub render_content: Option<(Mesh, Transform)>,
    hmap: Vec<Vec<f32>>,

    pub min: Vec3,
    pub max: Vec3,
}

impl Chunk {
    pub fn new(pos: (i64, i64), noise: &Fbm<Perlin>, seed: u64) -> Self {
        Self {
            origin: I64Vec3::new(pos.0 * CASES as i64, 0, pos.1 * CASES as i64),
            render_content: None,
            hmap: Self::generate(pos, noise, seed),
            max: Vec3::ZERO,
            min: Vec3::ZERO,
        }
    }

    pub fn generate(pos: (i64, i64), noise: &Fbm<Perlin>, _seed: u64) -> Vec<Vec<f32>> {
        let (cx, cz) = pos;
        let mut content = vec![vec![0.0; SX]; SZ];

        for z in 0..SZ {
            for x in 0..SX {
                // -1 pour la marge
                let wx = cx * 16 + x as i64 - 1;
                let wz = cz * 16 + z as i64 - 1;
                content[z][x] = hauteur(noise, wx, wz) as f32; // [z][x]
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

    /// Construit la géométrie du chunk et met à jour `min` / `max`.
    pub fn geometrie(&mut self) -> (Vec<Vertex>, Vec<u32>) {
        const CASES: usize = 16;
        let mut sommets = Vec::with_capacity(CASES * CASES * 4);
        let mut indices = Vec::with_capacity(CASES * CASES * 6);

        // coin (x, z) du chunk ; +1 pour sauter la marge
        let coin = |x: usize, z: usize, uv: [f32; 2]| {
            let (hx, hz) = (x + 1, z + 1);
            let normal = vec3(
                self.hmap[hz][hx - 1] - self.hmap[hz][hx + 1],
                2.0,
                self.hmap[hz - 1][hx] - self.hmap[hz + 1][hx],
            )
            .normalize();

            Vertex {
                position: [x as f32, self.hmap[hz][hx], z as f32],
                normal: normal.to_array(),
                ao: 1.0,
                uv,
            }
        };

        for z in 0..CASES {
            for x in 0..CASES {
                let h = self.hmap[z + 1][x + 1];
                let tuile = if h < 55.0 {
                    (1, 1)
                } else if h > 75.0 {
                    (1, 0)
                } else {
                    (0, 0)
                };
                let uv = Block::tile_uvs(tuile);
                let base = sommets.len() as u32;

                sommets.extend([
                    coin(x, z, uv[0]),
                    coin(x + 1, z, uv[1]),
                    coin(x + 1, z + 1, uv[2]),
                    coin(x, z + 1, uv[3]),
                ]);
                indices.extend([0, 3, 1, 1, 3, 2].map(|i| base + i));
            }
        }

        (sommets, indices)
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

    pub fn height_map(&self) -> &Vec<Vec<f32>> {
        &self.hmap
    }
}

fn hauteur(noise: &Fbm<Perlin>, wx: i64, wz: i64) -> f64 {
    let n = noise.get([wx as f64 * 0.01, wz as f64 * 0.01]);
    (63.0 + n * 15.0).clamp(1.0, (SY - 1) as f64)
}

/// Nombre pseudo-aléatoire stable pour une colonne
fn hash(seed: u64, wx: i64, wz: i64) -> u64 {
    let mut h = seed
        ^ (wx as u64).wrapping_mul(0x9E3779B97F4A7C15)
        ^ (wz as u64).wrapping_mul(0xC2B2AE3D27D4EB4F);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D049BB133111EB);
    h ^ (h >> 31)
}
