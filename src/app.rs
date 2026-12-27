use std::sync::{Arc, Mutex};

use glium::{Display, glutin::surface::WindowSurface};
use winit::{
    application::ApplicationHandler, dpi::PhysicalPosition, event::{DeviceEvent, ElementState, WindowEvent}, event_loop::ActiveEventLoop, keyboard::{KeyCode, PhysicalKey}, window::{CursorGrabMode, Window, WindowId},
};

use crate::{
    game::Game, inputmanager::InputManager, renderer::Renderer, texturemanager::TextureManager,
};

#[derive(Default)]
pub struct App {
    window: Option<Arc<Window>>,
    display: Option<Arc<Display<WindowSurface>>>,
    renderer: Option<Renderer>,
    game: Option<Game>,
    input_manager: Option<Arc<Mutex<InputManager>>>,
    texture_manager: Option<Arc<Mutex<TextureManager>>>,
    fps: Option<FpsCounter>,
    release: bool,
    focus: bool,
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
        let input = Arc::new(Mutex::new(InputManager::new()));

        let tex = Arc::new(Mutex::new(TextureManager::new()));
        let renderer =
            pollster::block_on(Renderer::new(window.clone(), display.clone(), tex.clone()));
        let mut game = Game::new(&renderer, input.clone());
        game.reload_chunks();
        self.game = Some(game);

        self.renderer = Some(renderer);
        window.request_redraw();
        self.window = Some(window);
        self.display = Some(display);
        self.texture_manager = Some(tex);
        self.input_manager = Some(input);

        self.fps = Some(FpsCounter::new());
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                if let Some(renderer) = &mut self.renderer {
                    if let Some(game) = &mut self.game {
                        renderer.render(game.objects(), game.chunks(), &game.camera());
                    }
                }
                if let Some(window) = &self.window {
                    window.request_redraw();
                    if let Some(fpsc) = &mut self.fps {
                        if let Some(fps) = fpsc.tick() {
                            window.set_title(&format!("AyaForge - {fps:.0} FPS"));
                        }
                        if self.focus {
                            if let Some(imr) = &mut self.input_manager {
                                let mut im = imr.lock().unwrap();
                                im.set_released(!(self.focus && !self.release));
                            }
                            set_capture(window, self.focus && !self.release);
                            
                        }
                    }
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
            WindowEvent::Focused(focus) => {
                self.focus = focus;
                self.release = false;
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let Some(im) = &mut self.input_manager {
                    if let PhysicalKey::Code(code) = event.physical_key {
                        if code == PhysicalKey::Code(KeyCode::AltLeft) {
                            self.release = event.state == ElementState::Pressed;
                            if let Some(window) = &self.window {
                                let size = window.inner_size();
                                let centre = PhysicalPosition::new(size.width / 2, size.height / 2);
                                let _ = window.set_cursor_position(centre);
                            }
                        } else {
                        }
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

    fn device_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _device_id: winit::event::DeviceId,
        event: winit::event::DeviceEvent,
    ) {
        match event {
            DeviceEvent::MouseMotion { delta } => {
                if let Some(t_manager) = &self.input_manager {
                    let mut manager = t_manager.lock().unwrap();
                    {
                        manager.set_delta_mouse(delta);
                    }
                }
            }
            // DeviceEvent::MouseWheel { delta } => todo!(),
            _ => (),
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(game) = &mut self.game {
            game.update();
        }
    }
}

fn set_capture(window: &Window, capture: bool) {
    if capture {
        // Locked n'existe pas partout (X11), d'où le repli sur Confined
        let _ = window
            .set_cursor_grab(CursorGrabMode::Locked)
            .or_else(|_| window.set_cursor_grab(CursorGrabMode::Confined));
    } else {
        let _ = window.set_cursor_grab(CursorGrabMode::None);
    }
    window.set_cursor_visible(!capture);
}

use std::time::Instant;

pub struct FpsCounter {
    debut: Instant,
    frames: u32,
}

impl FpsCounter {
    pub fn new() -> Self {
        Self {
            debut: Instant::now(),
            frames: 0,
        }
    }

    /// À appeler une fois par image. Renvoie les FPS une fois par seconde.
    pub fn tick(&mut self) -> Option<f32> {
        self.frames += 1;
        let ecoule = self.debut.elapsed().as_secs_f32();
        if ecoule < 1.0 {
            return None;
        }

        let fps = self.frames as f32 / ecoule;
        *self = Self::new();
        Some(fps)
    }
}
