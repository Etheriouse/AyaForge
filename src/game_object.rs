use std::{sync::Arc};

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
    pub position: glam::Vec3,
    pub rotation: glam::Quat,
    pub scale: glam::Vec3,
}

impl Transform {
    pub fn new() -> Self {
        Self {
            position: glam::Vec3::ZERO,
            rotation: glam::Quat::IDENTITY,
            scale: glam::Vec3::ONE,
        }
    }

    pub fn matrix(&self) -> glam::Mat4 {
        glam::Mat4::from_scale_rotation_translation(self.scale, self.rotation, self.position)
    }
}