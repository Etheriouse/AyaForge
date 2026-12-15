pub mod render {
    use std::sync::Arc;

    use wgpu::Surface;
    use winit::window::Window;

    pub struct Renderer {
        surface: Surface<'static>,
        pub window: Arc<Window>,
    }

    impl Renderer {
        pub fn new(window: Arc<Window>) -> Result<Self, ()> {
            let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
                backends: wgpu::Backends::PRIMARY, // vulkan dx12 etc
                flags: Default::default(),
                memory_budget_thresholds: Default::default(),
                backend_options: Default::default(),
                display: None,
            });
            let surface = instance.create_surface(window.clone()).unwrap();

            // let adapter = instance
            //     .request_adapter(&wgpu::RequestAdapterOptions {
            //         power_preference: wgpu::PowerPreference::default(),
            //         compatible_surface: Some(&surface),
            //         force_fallback_adapter: false,
            //         apply_limit_buckets: true,
            //     })
            //     .await?;

            Ok(Self { surface, window })
        }

        pub fn render(&self) {
        }
    }
}
