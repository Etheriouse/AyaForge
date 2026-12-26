use std::{sync::Arc};

use crate::render::{mesh::Mesh, transform::Transform};

/**
 * One instance mesh, multiple gameobject
 */
pub struct Object {
    pub mesh: Arc<Mesh>,
    pub transform: Transform,
}

impl Object {
    pub fn new(mesh: Arc<Mesh>, transform: Transform) -> Self {
        Self { mesh, transform }
    }
}