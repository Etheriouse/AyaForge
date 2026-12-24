use std::{sync::Arc, vec};

use glam::{Mat4, Vec3, vec3};
use wgpu::util::DeviceExt;

use crate::vertex::Vertex;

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

pub struct Mesh {
    pub vertex_buffer: wgpu::Buffer,
    pub _vertex_count: u32,

    pub index_buffer: wgpu::Buffer,
    pub index_count: u32,
}

impl Mesh {
    pub fn new(device: &wgpu::Device, vertices: &[Vertex], indices: &[u32]) -> Self {
        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Mesh Vertex Buffer"),
            contents: bytemuck::cast_slice(vertices),
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        });

        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Mesh Index Buffer"),
            contents: bytemuck::cast_slice(indices),
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
        });

        Self {
            vertex_buffer,
            _vertex_count: vertices.len() as u32,
            index_buffer,
            index_count: indices.len() as u32,
        }
    }
}

pub struct Camera {
    vertical_fov: f32,
    aspect: f32,
    near: f32,
    far: f32,
    pos: Vec3,
    look: Vec3,

    pub camera_buffer: wgpu::Buffer,
    pub camera_count: u32,

    pub bind_group: wgpu::BindGroup,
}

impl Camera {
    pub fn new(
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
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

        let projview = (proj * view).to_cols_array();

        let camera_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Mesh Vertex Buffer"),
            contents: bytemuck::cast_slice(&projview),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Camera bind group"),
            layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: camera_buffer.as_entire_binding(),
            }],
        });

        Self {
            vertical_fov,
            aspect,
            near,
            far,
            pos,
            look,
            camera_buffer,
            camera_count: projview.len() as u32,
            bind_group,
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
