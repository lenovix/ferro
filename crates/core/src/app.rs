use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::*,
    event_loop::{ActiveEventLoop, EventLoop},
    window::{Window, WindowAttributes},
};

use ferro_renderer::Renderer;
use pollster;

pub struct App {
    renderer: Option<Renderer<'static>>,
    window: Option<&'static Window>,
}

impl App {
    pub fn new() -> Self {
        Self {
            renderer: None,
            window: None,
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        // Buat window
        let window_attributes = WindowAttributes::default()
            .with_title("Ferro Example")
            .with_inner_size(LogicalSize::new(800.0, 600.0));

        let window = event_loop.create_window(window_attributes).unwrap();

        // Leak window agar punya lifetime 'static
        let boxed_window = Box::new(window);
        let leaked_window: &'static Window = Box::leak(boxed_window);

        // Init renderer
        let renderer = pollster::block_on(Renderer::new(leaked_window));

        // Simpan reference window & renderer
        self.window = Some(leaked_window);
        self.renderer = Some(renderer);
    }

    fn window_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        if let Some(window) = self.window {
            if window.id() != window_id {
                return;
            }
        }

        match event {
            WindowEvent::CloseRequested => std::process::exit(0),
            WindowEvent::Resized(size) => {
                if let Some(renderer) = &mut self.renderer {
                    renderer.resize(size);
                }
            }
            WindowEvent::RedrawRequested => {
                if let Some(renderer) = &mut self.renderer {
                    renderer.render();
                }
            }
            _ => {}
        }
    }
}

pub fn run_app() {
    let event_loop = EventLoop::new().unwrap();
    let mut app = App::new();
    event_loop.run_app(&mut app).unwrap();
}
