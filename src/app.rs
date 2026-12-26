use std::sync::{Arc, Mutex};

use glium::{Display, glutin::surface::WindowSurface};
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::ActiveEventLoop,
    keyboard::PhysicalKey,
    window::{Window, WindowId},
};

use crate::{game::Game, inputmanager::InputManager, renderer::Renderer};

#[derive(Default)]
pub struct App {
    window: Option<Arc<Window>>,
    display: Option<Arc<Display<WindowSurface>>>,
    renderer: Option<Renderer>,
    game: Option<Game>,
    input_manager: Option<Arc<Mutex<InputManager>>>,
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

        let renderer = pollster::block_on(Renderer::new(window.clone(), display.clone()));
        self.game = Some(Game::new(&renderer, 13));

        self.renderer = Some(renderer);
        window.request_redraw();
        self.window = Some(window);
        self.display = Some(display);
        self.input_manager = Some(Arc::new(Mutex::new(InputManager::new())));
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                if let Some(renderer) = &mut self.renderer {
                    if let Some(game) = &mut self.game {
                        renderer.render(game.objects(), &game.camera());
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
            WindowEvent::KeyboardInput { event, .. } => {
                if let Some(im) = &mut self.input_manager {
                    if let PhysicalKey::Code(code) = event.physical_key {
                        match event.state {
                            winit::event::ElementState::Pressed => im.lock().unwrap().press(code),
                            winit::event::ElementState::Released => {
                                im.lock().unwrap().release(code)
                            }
                        }
                    }
                }
            }
            _ => (),
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(game) = &mut self.game {
            game.update();
        }
    }
}
