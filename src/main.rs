mod args;
//mod cpu;
//mod window;

mod cartridge;
mod cpu;
mod cpu_map;
mod getset;
mod header;
mod memory;
mod nes;
mod ppu;
mod ppu_map;

use crate::args::Settings;
use crate::cartridge::Cartridge;
use crate::nes::Nes;

fn main() {
    let settings = Settings::new();

    let cart = Cartridge::load_from_file(&settings.rom_file);
    let mut nes = Nes::new(cart);

    for it in 1.. {
        nes.step();
    }
}
