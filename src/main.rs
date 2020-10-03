mod args;
//mod cpu;
//mod window;

mod cartridge;
mod cpu;
mod cpu_map;
mod getset;
mod header;
mod memory;
mod ppu;
mod ppu_map;

//mod nes;

use crate::args::Settings;
use crate::cartridge::Cartridge;
use crate::cpu::cpu::Cpu;
use crate::cpu_map::CpuMap;
use crate::getset::GetSet;
use crate::memory::Memory;
use crate::ppu::ppu::Ppu;
use crate::ppu_map::PpuMap;

fn main() {
    let settings = Settings::new();

    let mut cpu_ram = Memory::new(0x800);
    let mut ppu_ram = Memory::new(0x4000);
    let mut cart = Cartridge::load_from_file(&settings.rom_file);

    // cpu
    let mut cpu = Cpu::new();
    let mut ppu = Ppu::new();

    let mut acc_cpu_cyc = 0;
    for it in 1.. {
        // run cpu
        let mut cpu_map = CpuMap::new(&mut cpu_ram, &mut ppu, cart.cpu_view());
        let cpu_cyc = cpu.run_instruction(&mut cpu_map) as usize;
        acc_cpu_cyc += cpu_cyc;

        // run ppu
        let mut ppu_map = PpuMap::new(&mut ppu_ram, cart.ppu_view());
        let vblank = ppu.run_instruction(&mut ppu_map, 3 * cpu_cyc as u8);
        if vblank {
            cpu.nmi();
        }
    }
}
