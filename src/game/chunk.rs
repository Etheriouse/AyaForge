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
    height: 256,
};

const SX: usize = 16;
const SY: usize = 256;
const SZ: usize = 16;

const RAYON: i64 = 2; // débordement maximal du feuillage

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

    pub fn generate(pos: (i64, i64), noise: &Fbm<Perlin>, seed: u64) -> Vec<Vec<Vec<Block>>> {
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
                let h = hauteur(noise, wx, wz);

                for y in h..=60 {
                    content[y][x][z] = Block::new(TypeBlock::Water);
                }

                for y in 0..=h {
                    content[y][x][z] = if y == h {
                        if y > 61 {
                            Block::new(TypeBlock::Grass)
                        } else if y > 55 {
                            Block::new(TypeBlock::Sand)
                        } else {
                            Block::new(TypeBlock::Gravel)
                        }
                    } else if y + 4 > h {
                        if y > 61 {
                            Block::new(TypeBlock::Dirt)
                        } else if y > 55 {
                            Block::new(TypeBlock::Sand)
                        } else {
                            Block::new(TypeBlock::Gravel)
                        }
                    } else {
                        Block::new(TypeBlock::Stone)
                    };
                }
            }
        }

        let (sx, sz) = (SX as i64, SZ as i64);

        // pose un bloc s'il tombe dans CE chunk
        let mut poser = |wx: i64, y: usize, wz: i64, t: TypeBlock| {
            let (x, z) = (wx - cx * sx, wz - cz * sz);
            if x < 0 || x >= sx || z < 0 || z >= sz || y >= SY as usize {
                return;
            }
            let bloc = &mut content[y][x as usize][z as usize];
            // les feuilles ne remplacent que l'air
            if t != TypeBlock::Leave || bloc.is_air() {
                *bloc = Block::new(t);
            }
        };

        for wx in cx * sx - RAYON..(cx + 1) * sx + RAYON {
            for wz in cz * sz - RAYON..(cz + 1) * sz + RAYON {
                let r = hash(seed, wx, wz);
                if r % 120 != 0 {
                    continue; // environ 1 arbre pour 120 colonnes
                }
                let sol = hauteur(noise, wx, wz);
                if sol <= 61 {
                    continue; // seulement sur l'herbe
                }
                let tronc = 4 + ((r >> 8) % 3) as usize; // 4 à 6 blocs
                let sommet = sol + tronc;

                // feuillage : deux couches larges, puis deux petites
                for (dy, rayon) in [(-2i64, 2i64), (-1, 2), (0, 1), (1, 1)] {
                    let y = (sommet as i64 + dy) as usize;
                    for dx in -rayon..=rayon {
                        for dz in -rayon..=rayon {
                            if dx.abs() == rayon && dz.abs() == rayon {
                                continue; // coins arrondis
                            }
                            poser(wx + dx, y, wz + dz, TypeBlock::Leave);
                        }
                    }
                }

                for y in sol + 1..=sommet {
                    poser(wx, y, wz, TypeBlock::Log);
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

fn hauteur(noise: &Fbm<Perlin>, wx: i64, wz: i64) -> usize {
    let n = noise.get([wx as f64 * 0.01, wz as f64 * 0.01]);
    (63.0 + n * 30.0).clamp(1.0, (SY - 1) as f64) as usize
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
