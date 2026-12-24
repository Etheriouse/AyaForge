use std::sync::Arc;

use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop},
    window::{Window, WindowId},
};

use crate::{game::Game, renderer::Renderer};

#[derive(Default)]
pub struct App {
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    game: Option<Game>
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let window = Arc::new(
            event_loop
                .create_window(Window::default_attributes().with_title("AyaForge"))
                .unwrap(),
        );
        
        let renderer = pollster::block_on(Renderer::new(window.clone(), 1024));
        let game = Game::new(&renderer, 13);
        
        for (i, c) in game.chunks().iter().enumerate() {
            renderer.set_chunk_in_buffer(i as u32, c.origin());
        }


        self.game = Some(game);
        
        self.renderer = Some(renderer);
        window.request_redraw();
        self.window = Some(window);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                if let Some(renderer) = &self.renderer {
                    if let Some(game) = &mut self.game {
                        renderer.render(game.chunks(), game.objects(), &game.camera);
                    }
                }
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            WindowEvent::Resized(size) => {
                if let Some(renderer) = &mut self.renderer {
                    renderer.resize(size.width, size.height);
                }
                if let Some(game) = &mut self.game {
                    game.camera.resize(size.width, size.height);
                }
            }
            _ => (),
        }
    }
}