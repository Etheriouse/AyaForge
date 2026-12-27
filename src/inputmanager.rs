use std::collections::HashSet;

use winit::keyboard::KeyCode;

pub struct InputManager {
    keys: HashSet<KeyCode>,
    mouse_delta: (f64, f64),
    released: bool,
}

impl InputManager {

    pub fn new() -> Self {
        Self { keys: HashSet::new(), mouse_delta: (0.0, 0.0), released: false }
    }

    pub fn press(&mut self, key: KeyCode) {
        self.keys.insert(key);
    }

    pub fn release(&mut self, key: KeyCode) {
        self.keys.remove(&key);
    }

    pub fn is_key_pressed(&self, key: KeyCode) -> bool {
        self.keys.contains(&key)
    }

    pub fn set_delta_mouse(&mut self, delta: (f64, f64)) {
        self.mouse_delta = delta;
    }

    pub fn delta_mouse(&mut self) -> &mut (f64, f64) {
        &mut self.mouse_delta
    }

    pub fn set_released(&mut self, v: bool) {
        self.released = v;

    }

    pub fn is_released(&self) -> bool {
        self.released
    }
}