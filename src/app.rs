use std::sync::Arc;

use glium::{Display, glutin::{surface::WindowSurface}};
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::ActiveEventLoop,
    window::{Window, WindowId},
};

use crate::{game::Game, renderer::Renderer};

#[derive(Default)]
pub struct App {
    window: Option<Arc<Window>>,
    display: Option<Arc<Display<WindowSurface>>>,
    renderer: Option<Renderer>,
    game: Option<Game>
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let (w, d) = glium::backend::glutin::SimpleWindowBuilder::new()
            .with_title("AyaForge")
            .build(event_loop);

        let window = Arc::new(w);
        let display = Arc::new(d);

        let renderer = pollster::block_on(Renderer::new(window.clone(), display.clone(), 1024));
        self.game = Some(Game::new(&renderer, 13));

        self.renderer = Some(renderer);
        window.request_redraw();
        self.window = Some(window);
        self.display = Some(display);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                if let Some(renderer) = &mut self.renderer {
                    if let Some(game) = &mut self.game {
                        renderer.render(game.chunks(), game.objects(), &game.camera());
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

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(game) = &mut self.game {
            game.update();
        }
    }
}
