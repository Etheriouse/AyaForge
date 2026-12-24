use glam::{Mat4, Vec3};


pub struct Camera {
    vertical_fov: f32,
    aspect: f32,
    near: f32,
    far: f32,
    pos: Vec3,
    look: Vec3,

}

impl Camera {
    pub fn new(
        vertical_fov: f32,
        aspect: f32,
        near: f32,
        far: f32,
        pos: Vec3,
        look: Vec3,
    ) -> Self {
        let proj = glam::camera::rh::proj::directx::perspective(
            vertical_fov.to_radians(),
            aspect,
            near,
            far,
        );
        let view = glam::camera::rh::view::look_at_mat4(pos, look, glam::Vec3::Y);

        let _projview = (proj * view).to_cols_array();

       

        Self {
            vertical_fov,
            aspect,
            near,
            far,
            pos,
            look,
        }
    }

    pub fn matrix(&self) -> Mat4 {
        let proj = glam::camera::rh::proj::directx::perspective(
            self.vertical_fov.to_radians(),
            self.aspect,
            self.near,
            self.far,
        );
        let view = glam::camera::rh::view::look_at_mat4(self.pos, self.look, glam::Vec3::Y);
        proj * view
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.aspect = width as f32 / height as f32;
    }
}
