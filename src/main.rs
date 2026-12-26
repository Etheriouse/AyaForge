use glium::winit::event_loop::{ControlFlow, EventLoop};

use crate::app::App;

mod app;
mod game;
mod chunk;
mod renderer;
mod render;
mod inputmanager;
mod texturemanager;


fn main() {
    println!("Hello, world!");

    let event_loop = EventLoop::new().unwrap();

    // ControlFlow::Poll continuously runs the event loop, even if the OS hasn't
    // dispatched any events. This is ideal for games and similar applications.
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = App::default();
    let _ = event_loop.run_app(&mut app);
}

