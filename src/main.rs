use glium::winit::event_loop::{ControlFlow, EventLoop};

use crate::app::App;

mod app;
mod game;
mod game_object;
mod chunk;
mod mesh;
mod camera;
mod renderer;
mod vertex;

fn main() {
    println!("Hello, world!");

    let event_loop = EventLoop::new().unwrap();

    // ControlFlow::Poll continuously runs the event loop, even if the OS hasn't
    // dispatched any events. This is ideal for games and similar applications.
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = App::default();
    let _ = event_loop.run_app(&mut app);
}

