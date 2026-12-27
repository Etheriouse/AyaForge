use std::{sync::Arc};

use crate::render::{mesh::Mesh, transform::Transform};

/**
 * One instance mesh, multiple gameobject
 */
pub struct Object {
    pub mesh: Arc<Mesh>,
    pub transform: Transform,
    pub id: String,
}

impl Object {
    pub fn _new(mesh: Arc<Mesh>, transform: Transform, id: &str) -> Self {
        Self { mesh, transform, id: id.to_string() }
    }
}