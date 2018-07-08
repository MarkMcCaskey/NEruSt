use sdl2::{
    self, event::Event, keyboard::Keycode, pixels::{Color, PixelFormatEnum}, rect::{Point, Rect},
    render::Canvas, video::Window, Sdl,
};

pub struct EmuWindow {
    sdl_context: Sdl,
    window: Window,
    canvas: Canvas<Window>,
}

impl EmuWindow {
    pub fn new() -> Result<Self, String> {
        let sdl_context = sdl2::init()?;
        let video_subsystem = sdl_context.video()?;
        let window = video_subsystem
            .window("Rust NES emulator", 800, 600)
            .position_centered()
            .build()
            .unwrap_or(return Err("Could not create window".to_owned()));
        let mut canvas = window
            .into_canvas()
            .software()
            .build()
            .unwrap_or(return Err("Could not create canvas".to_owned()));
        Ok(Self {
            sdl_context,
            window,
            canvas,
        })
    }
}
