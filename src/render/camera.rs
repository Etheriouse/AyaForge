use std::f64::consts::{FRAC_2_PI, FRAC_PI_2};

use glam::{Mat4, Vec3};

pub struct Camera {
    vertical_fov: f32,
    aspect: f32,
    near: f32,
    pub far: f32,
    pub pos: Vec3,
    look: Vec3,
    pub yaw: f64,
    pub pitch: f64,
}

impl Camera {
    pub fn new(vertical_fov: f32, aspect: f32, near: f32, far: f32, pos: Vec3, look: Vec3) -> Self {
        Self {
            vertical_fov,
            aspect,
            near,
            far,
            pos,
            look,
            yaw: -FRAC_2_PI,
            pitch: 0.0,
        }
    }

    pub fn matrix(&self) -> (Mat4, Mat4) {
        let proj = glam::camera::rh::proj::opengl::perspective(
            self.vertical_fov.to_radians(),
            self.aspect,
            self.near,
            self.far,
        );
        let view = glam::camera::rh::view::look_at_mat4(self.pos, self.look, glam::Vec3::Y);
        (proj, view)
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.aspect = width as f32 / height as f32;
    }

    pub fn rotate(&mut self, (dx, dy): (f64, f64)) {
        const SENS: f64 = 0.002;

        self.yaw += dx * SENS;
        self.pitch -= dy * SENS; // souris vers le bas = dy positif

        // évite de passer par la verticale, où la vue se retourne
        let limite = FRAC_PI_2 - 0.01;
        self.pitch = self.pitch.clamp(-limite, limite);

        self.look = self.pos + self.forward();
    }

    pub fn translate(&mut self, mv: &Vec3) {
        self.pos += *mv;
        self.look += *mv;
    }

    pub fn forward(&self) -> Vec3 {
        Vec3::new(
            self.yaw.cos() as f32 * self.pitch.cos() as f32,
            self.pitch.sin() as f32,
            self.yaw.sin() as f32 * self.pitch.cos() as f32,
        )
    }
}
