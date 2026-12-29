use std::{
    collections::HashMap,
    matches, println,
    sync::{Arc, Mutex},
    time::{Instant, SystemTime, UNIX_EPOCH},
    vec,
};

use glam::{I64Vec3, Vec3};
use glium::{Display, glutin::surface::WindowSurface};
use noise::{Fbm, MultiFractal, Perlin};
use winit::keyboard::KeyCode;

use crate::{
    game::{self, Chunk, TypeBlock},
    inputmanager::InputManager,
    render::{Camera, Mesh, Object, Transform},
    renderer::Renderer,
};

pub const DAY_DURATION_S: f32 = 60.0 * 4.0; // secondes pour un tour complet

pub struct Game {
    objects_: Vec<Object>,
    loaded_chunk: HashMap<(i64, i64), Chunk>,
    display: Arc<Display<WindowSurface>>,
    input_manager: Arc<Mutex<InputManager>>,
    render_distance: u32,
    pub camera: Camera,
    daytime: f32,
    gametime: u128,
    noise: Fbm<Perlin>,
    start: Instant,
    last: Instant,
}

impl Game {
    pub fn new(renderer: &Renderer, manager: Arc<Mutex<InputManager>>) -> Self {
        let (w, h) = renderer.size();

        let render_distance = 80;

        let trans = Transform::new();

        Self {
            objects_: vec![Object::_new(
                Mesh::_load(&renderer.display, "assets/objects/maxwell.obj").into(),
                trans,
                "dingus",
            )],
            loaded_chunk: HashMap::new(),
            camera: Camera::new(
                60.0,
                w as f32 / h as f32,
                1.0,
                10000.0,
                Vec3::new(40.0, 600.0, 250.0), // au-dessus du terrain
                Vec3::new(40.0, 315.0, 40.0),  // le milieu du chunk (0, 0)
            ),
            last: Instant::now(),
            input_manager: manager,
            render_distance,
            display: renderer.display.clone(),
            noise: Fbm::<Perlin>::new(
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .expect("error creation seed")
                    .as_secs() as u32,
            )
            .set_octaves(5),
            daytime: 0.5,
            gametime: 0,
            start: Instant::now(),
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

    pub fn sun_dir(&self) -> Vec3 {
        let angle = self.daytime / game::DAY_DURATION_S * std::f32::consts::TAU;
        Vec3::new(angle.cos(), angle.sin(), 0.5).normalize()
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
    pub fn build_chunk(&mut self, pos: (i64, i64)) {
        // if let Some(chunk) = &self.loaded_chunk.get(&pos) {
        //     let blocks = chunk.height_map();
        //     for x in 0..game::SIZE.width as usize {
        //         for z in 0..game::SIZE.lenght as usize {
        //             let height = &blocks[x][z];

        //             let (mut v, mut i) = chunk.geometrie();
        //             let base = vertices.len() as u32;

        //             indices.extend(i.into_iter().map(|n| n + base));
        //             vertices.extend(v.into_iter().map(|mut s| {
        //                 let c = s.position; // coin en 0/1, AVANT d'ajouter x, y, z
        //                 let n = s.normal;
        //                 let dir = I64Vec3::new(n[0] as i64, n[1] as i64, n[2] as i64);
        //                 s.position[0] += x as f32;
        //                 s.position[1] += *height;
        //                 s.position[2] += z as f32;
        //                 s
        //             }));
        //         }
        //     }
        // }

        if let Some(chunk) = self.loaded_chunk.get_mut(&pos) {
            let (vertices, indices) = chunk.geometrie();
            chunk.build_chunk(&self.display, &vertices, &indices);
        }
    }

    pub fn _unbuild_chunk(&mut self, _pos: (i32, i32)) {}
}

impl Game {
    pub fn reload_chunks(&mut self) {
        let rd = self.render_distance as i64;

        self.loaded_chunk.clear();

        for i in -rd..=rd {
            for j in -rd..=rd {
                self.load_chunk((i, j));
            }
        }

        for i in -rd..=rd {
            for j in -rd..=rd {
                self.build_chunk((i, j));
            }
        }

        let triangles: usize = self
            .loaded_chunk
            .values()
            .filter_map(|c| c.render_content.as_ref())
            .map(|(mesh, _transform)| mesh.indices.len() / 3)
            .sum();

        println!("{triangles} triangles");
    }

    pub fn load_chunk(&mut self, pos: (i64, i64)) {
        self.loaded_chunk
            .insert(pos, Chunk::new(pos, &self.noise, 0));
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
        let light = self.sun_dir() * 2000.0;
        for obj in &mut self.objects_ {
            obj.transform.rotate(Vec3::Y, delta * 12.0);
            obj.transform.translate(&light);
        }
        self.gametime = self.start.elapsed().as_millis();
        self.daytime = (self.gametime as f64 / 1000.0) as f32 % DAY_DURATION_S;
    }

    pub fn input(&mut self, delta: f32) {
        {
            let mut im = self.input_manager.lock().unwrap();
            let forward = Vec3::new(
                self.camera.yaw.cos() as f32,
                0.0,
                self.camera.yaw.sin() as f32,
            );
            let right = forward.cross(Vec3::Y);

            let mut dir = Vec3::ZERO;
            let speed = 100.0;
            if im.is_key_pressed(KeyCode::KeyA) {
                dir -= right;
            }
            if im.is_key_pressed(KeyCode::KeyD) {
                dir += right;
            }
            if im.is_key_pressed(KeyCode::KeyW) {
                dir += forward;
            }
            if im.is_key_pressed(KeyCode::KeyS) {
                dir -= forward;
            }
            if im.is_key_pressed(KeyCode::KeyE) {
                dir.y = -1.0;
            }
            if im.is_key_pressed(KeyCode::Space) {
                dir.y = 1.0;
            }

            self.camera
                .translate(&(dir.normalize_or_zero() * delta * speed)); // THE FUCKING SOLUTION TO NOT MOVE FASTER IN DIAGONAL

            if !im.is_released() {
                self.camera.rotate(std::mem::take(im.delta_mouse())); // take the value to not rotate constalty
            }
        }
    }
}
