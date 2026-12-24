use std::sync::Arc;

use winit::window::Window;

use crate::{
    camera::Camera, chunk::Chunk, game_object::GameObject
};


pub struct Renderer {
}

impl Renderer {
    pub async fn new(window: Arc<Window>, max_chunk: usize) -> Self {

        Self {}
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }

    }

    pub fn size(&self) -> (u32, u32) {
        // (self.config.width, self.config.height)
        (0, 0)
    }

    pub fn render(&self, chunks: &[Chunk], objects: &[GameObject], camera: &Camera) {
    
    }
}
