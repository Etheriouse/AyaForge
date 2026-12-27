use std::{
    collections::HashMap,
    matches, println,
    sync::{Arc, Mutex},
    time::Instant,
    vec,
};

use glam::{I64Vec3, Quat, Vec3};
use glium::{Display, glutin::surface::WindowSurface};
use noise::{Fbm, MultiFractal, Perlin};
use winit::keyboard::KeyCode;

use crate::{
    game::{self, Chunk, TypeBlock},
    inputmanager::InputManager,
    render::{Camera, Mesh, Object, Transform, Vertex},
    renderer::Renderer,
};

pub struct Game {
    objects_: Vec<Object>,
    loaded_chunk: HashMap<(i64, i64), Chunk>,
    display: Arc<Display<WindowSurface>>,
    input_manager: Arc<Mutex<InputManager>>,
    render_distance: u32,
    pub camera: Camera,

    noise: Fbm<Perlin>,
    last: Instant,
}

impl Game {
    pub fn new(renderer: &Renderer, manager: Arc<Mutex<InputManager>>) -> Self {
        let (w, h) = renderer.size();

        let render_distance = 16;

        Self {
            objects_: vec![],
            loaded_chunk: HashMap::new(),
            camera: Camera::new(
                60.0,
                w as f32 / h as f32,
                1.0,
                10000.0,
                Vec3::new(160.0, 300.0, 480.0),
                Vec3::ZERO,
            ),
            last: Instant::now(),
            input_manager: manager,
            render_distance,
            display: renderer.display.clone(),
            noise: Fbm::<Perlin>::new(0).set_octaves(5),
        }
    }
}

impl Game {
    pub fn objects(&self) -> &[Object] {
        &self.objects_
    }

    pub fn chunks(&self) -> &HashMap<(i64, i64), Chunk> {
        &self.loaded_chunk
    }

    pub fn camera(&self) -> &Camera {
        &self.camera
    }
}

pub const FACES: [I64Vec3; 6] = [
    I64Vec3::X,
    I64Vec3::NEG_X,
    I64Vec3::Y,
    I64Vec3::NEG_Y,
    I64Vec3::Z,
    I64Vec3::NEG_Z,
];

impl Game {
    pub fn is_opaque(&self, look: I64Vec3) -> bool {
        let w = game::SIZE.width as i64;
        let h = game::SIZE.height as i64;
        let l = game::SIZE.lenght as i64;

        if look.y < 0 {
            return true; // sous le monde : plein, donc pas de dessous
        }
        if look.y >= h {
            return false; // ciel : air, donc le dessus est dessiné
        }

        let chunk_pos = (look.x.div_euclid(w), look.z.div_euclid(l));
        let Some(chunk) = self.loaded_chunk.get(&chunk_pos) else {
            return false; // hors du monde : air, donc les bords sont dessinés
        };

        chunk.blocks()[look.y as usize][look.x.rem_euclid(w) as usize]
            [look.z.rem_euclid(l) as usize]
            .is_opaque()
    }

    pub fn build_chunk(&mut self, pos: (i64, i64), player: (i64, i64)) {
        let rd = self.render_distance;
        let width = (rd * 2 + 1) as i64;

        let mut vertices = Vec::new();
        let mut indices = Vec::new();

        let mut compteur: HashMap<[i64; 3], u32> = HashMap::new();

        if let Some(chunk) = &self.loaded_chunk.get(&pos) {
            let blocks = chunk.blocks();
            for y in 0..game::SIZE.height as usize {
                for x in 0..game::SIZE.width as usize {
                    for z in 0..game::SIZE.lenght as usize {
                        let block = &blocks[y][x][z];
                        if block.is_air() {
                            continue;
                        }
                        let look = I64Vec3::new(
                            x as i64 + pos.0 * game::SIZE.width as i64,
                            y as i64,
                            z as i64 + pos.1 * game::SIZE.lenght as i64,
                        );
                        let mut what_dir = Vec::new();
                        for dir in FACES {
                            let voisin = look + dir;
                            if !self.is_opaque(voisin) {
                                if pos == (0, 0) {
                                    // *compteur.entry(dir.to_array()).or_insert(0) += 1; // compteur: HashMap<[i64; 3], u32>
                                }
                                what_dir.push(dir); // return pos normal uv, indice
                            }
                        }

                        let (v, i) = block.mesh(&what_dir);
                        let base = vertices.len() as u32;

                        indices.extend(i.into_iter().map(|n| n + base));
                        vertices.extend(v.into_iter().map(|mut s| {
                            s.position[0] += x as f32;
                            s.position[1] += y as f32;
                            s.position[2] += z as f32;
                            s
                        }));
                    }
                }
            }
        }

        if let Some(chunk) = self.loaded_chunk.get_mut(&pos) {
            chunk.build_chunk(&self.display, &vertices, &indices);
        }
    }

    pub fn unbuild_chunk(&mut self, pos: (i32, i32)) {}
}

impl Game {
    pub fn reload_chunks(&mut self) {
        let rd = self.render_distance as i64;
        let width = (rd * 2 + 1) as i64;
        let player = (0, 0);

        self.loaded_chunk.clear();

        for i in -rd..=rd {
            for j in -rd..=rd {
                self.load_chunk((i, j));
            }
        }

        for i in -rd..=rd {
            for j in -rd..=rd {
                self.build_chunk((i, j), (0, 0));
            }
        }

        let triangles: usize = self
            .loaded_chunk
            .values()
            .filter_map(|c| c.render_content.as_ref())
            .map(|(mesh, _transform)| mesh.indices.len() / 3)
            .sum();

        println!("{triangles} triangles");

        // for c in &self.loaded_chunk {
        //     if let Some(cc) = c {
        //         println!("{:?}", cc.origin());
        //     }
        // }
    }

    pub fn load_chunk(&mut self, pos: (i64, i64)) {
        self.loaded_chunk.insert(pos, Chunk::new(pos, &self.noise, 0));
    }
}

impl Game {
    pub fn update(&mut self) {
        let delta = self.last.elapsed().as_secs_f32();
        self.last = Instant::now();
        self.input(delta);
        self.process(delta);
    }

    pub fn process(&mut self, delta: f32) {
        for obj in &mut self.objects_ {
            obj.transform.rotate(Vec3::Y, delta * 3.0);
        }
    }

    pub fn input(&mut self, delta: f32) {
        let mut toreload = false;
        {
            let im = self.input_manager.lock().unwrap();
            let mut dir = Vec3::new(0.0, 0.0, 0.0);
            let speed = 100.0;
            if im.is_key_pressed(KeyCode::KeyA) {
                dir.x = -1.0;
            }
            if im.is_key_pressed(KeyCode::KeyD) {
                dir.x = 1.0;
            }
            if im.is_key_pressed(KeyCode::KeyW) {
                dir.z = -1.0;
            }
            if im.is_key_pressed(KeyCode::KeyS) {
                dir.z = 1.0;
            }
            if im.is_key_pressed(KeyCode::KeyE) {
                dir.y = -1.0;
            }
            if im.is_key_pressed(KeyCode::Space) {
                dir.y = 1.0;
            }
            dir *= delta * speed;
            self.camera.translate(&dir);

            if im.is_key_pressed(KeyCode::KeyR) {
                toreload = true;
            }
        }

        if toreload {
            self.reload_chunks();
            // self.build_chunk((0, 0), (0, 0));
        }
    }
}
