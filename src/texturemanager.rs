use std::{collections::HashMap, io::Cursor};

use glium::{Display, Texture2d, glutin::surface::WindowSurface};

#[derive(Debug)]
pub struct TextureManager {
    textures: HashMap<String, Texture2d>,
}

impl TextureManager {
    pub fn new() -> Self {
        Self {
            textures: HashMap::new(),
        }
    }

    pub fn register(&mut self, display: &Display<WindowSurface>, id: &str, path: &str) {
        let img = image::open(path).unwrap().to_rgb8();
        let size = img.dimensions();
        let image = glium::texture::RawImage2d::from_raw_rgb_reversed(&img.into_raw(), size);
        let tex = glium::texture::Texture2d::new(display, image).unwrap();
        self.textures.insert(id.to_string(), tex);
    }

    pub fn get(&self, id: &str) -> Option<&Texture2d> {
        self.textures.get(id)
    }

    pub fn remove(&mut self, id: &str) {
        self.textures.remove(id);
    }
}
