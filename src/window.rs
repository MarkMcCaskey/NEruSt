use sdl2::{self, event::Event, keyboard::Keycode, render::Canvas, video::Window, Sdl};

pub struct EmuWindow {
    sdl_context: Sdl,
    canvas: Canvas<Window>,
}

impl EmuWindow {
    pub fn new() -> Result<Self, String> {
        let sdl_context = sdl2::init()?;
        let video_subsystem = sdl_context.video()?;
        let window = match video_subsystem
            .window("Rust NES emulator", 800, 600)
            .position_centered()
            .build()
        {
            Ok(v) => v,
            _ => return Err("Could not create window".to_owned()),
        };
        let canvas = match window.into_canvas().software().build() {
            Ok(v) => v,
            _ => return Err("Could not create canvas".to_owned()),
        };
        Ok(Self {
            sdl_context,
            canvas,
        })
    }

    pub fn draw(&mut self) {
        self.canvas.clear();
        self.canvas.present();
    }

    pub fn handle_events(&mut self) {
        for event in self.sdl_context.event_pump().unwrap().poll_iter() {
            match event {
                Event::Quit { .. } => ::std::process::exit(0),

                Event::KeyDown {
                    keycode: Some(keycode),
                    ..
                } => {
                    match keycode {
                        Keycode::A => (), // press A
                        Keycode::B => (), // press B
                        Keycode::Escape => ::std::process::exit(0),
                        _ => (),
                    }
                }
                _ => (),
            }
        }
    }
}
