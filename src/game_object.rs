use std::{sync::Arc};

use glam::{Mat4, Quat, Vec3};

use crate::{mesh::Mesh};

/**
 * One instance mesh, multiple gameobject
 */
pub struct GameObject {
    pub mesh: Arc<Mesh>,
    pub transform: Transform,
}

impl GameObject {
    pub fn new(mesh: Arc<Mesh>, transform: Transform) -> Self {
        Self { mesh, transform }
    }
}

pub struct Transform {
    pub position: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}

impl Transform {
    pub fn new() -> Self {
        Self {
            position: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        }
    }

    pub fn matrix(&self) -> glam::Mat4 {
        Mat4::from_scale_rotation_translation(self.scale, self.rotation, self.position)
    }
}

impl Transform {
    pub fn rotate(&mut self, axis: Vec3, angle: f32) {
        let delta = Quat::from_axis_angle(axis.normalize(), angle);
        self.rotation = (self.rotation * delta).normalize();
    }
}