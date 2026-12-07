use std::num::NonZeroU32;
use std::rc::Rc;

use softbuffer::{Context, Surface};
use tiny_skia::{Color, FillRule, Paint, PathBuilder, Pixmap, Rect, Transform};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop, OwnedDisplayHandle};
use winit::window::{Window, WindowId};

struct App {
    context: Context<OwnedDisplayHandle>,
    window: Option<Rc<Window>>,
    surface: Option<Surface<OwnedDisplayHandle, Rc<Window>>>,
}

impl App {
    fn render(&mut self) {
        let (Some(window), Some(surface)) = (&self.window, &mut self.surface) else {
            return;
        };

        let size = window.inner_size();
        let Some(width) = NonZeroU32::new(size.width) else {
            return;
        };
        let Some(height) = NonZeroU32::new(size.height) else {
            return;
        };

        if let Err(error) = surface.resize(width, height) {
            eprintln!("failed to resize software surface: {error}");
            return;
        }

        let Some(mut pixmap) = Pixmap::new(size.width, size.height) else {
            eprintln!("failed to allocate tiny-skia pixmap");
            return;
        };

        pixmap.fill(Color::from_rgba8(18, 22, 34, 255));

        let mut paint = Paint::default();
        paint.set_color_rgba8(86, 156, 214, 255);
        let Some(rect) = Rect::from_xywh(
            size.width as f32 * 0.15,
            size.height as f32 * 0.18,
            size.width as f32 * 0.70,
            size.height as f32 * 0.64,
        ) else {
            return;
        };
        let mut path = PathBuilder::new();
        path.push_rect(rect);
        let Some(path) = path.finish() else {
            return;
        };
        pixmap.fill_path(
            &path,
            &paint,
            FillRule::Winding,
            Transform::identity(),
            None,
        );

        let mut buffer = match surface.buffer_mut() {
            Ok(buffer) => buffer,
            Err(error) => {
                eprintln!("failed to acquire software buffer: {error}");
                return;
            }
        };

        for (index, pixel) in pixmap.data().chunks_exact(4).enumerate() {
            // softbuffer uses 0x00RRGGBB; tiny-skia stores RGBA8 bytes.
            buffer[index] =
                u32::from(pixel[2]) | (u32::from(pixel[1]) << 8) | (u32::from(pixel[0]) << 16);
        }

        if let Err(error) = buffer.present() {
            eprintln!("failed to present software buffer: {error}");
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            let attributes = Window::default_attributes()
                .with_title("Oxide Engine")
                .with_inner_size(LogicalSize::new(960.0, 540.0));
            let window = Rc::new(event_loop.create_window(attributes).expect("create window"));
            let surface = Surface::new(&self.context, window.clone()).expect("create surface");
            self.window = Some(window);
            self.surface = Some(surface);
        }

        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        let Some(window) = self.window.clone() else {
            return;
        };
        if window.id() != window_id {
            return;
        }

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => {
                self.render();
                window.request_redraw();
            }
            WindowEvent::Resized(_) => window.request_redraw(),
            _ => {}
        }
    }
}

fn main() {
    let event_loop = EventLoop::new().expect("create event loop");
    let context =
        Context::new(event_loop.owned_display_handle()).expect("create softbuffer context");
    let mut app = App {
        context,
        window: None,
        surface: None,
    };
    event_loop.run_app(&mut app).expect("run event loop");
}
