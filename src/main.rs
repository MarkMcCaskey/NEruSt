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

//mod nes;

use crate::args::Settings;
use crate::cartridge::Cartridge;
use crate::cpu::cpu::Cpu;
use crate::cpu_map::CpuMap;
use crate::memory::Memory;
use crate::ppu::Ppu;

fn main() {
    let settings = Settings::new();

    // The fakest blocks of memory
    let mut ram = Memory::new(0x2000);
    let mut ppu_memory = Memory::new(0x4000);
    let mut io = Memory::new(0x0020); // this will be... something... someday
    let mut cart = Cartridge::load_from_file(&settings.rom_file);

    // cpu
    let mut cpu = Cpu::new();
    let mut ppu = Ppu::new();

    // run 10 instructions
    let mut cpu_map = CpuMap {
        ram: &mut ram,
        ppu: &mut ppu,
        io: &mut io,
        cart: &mut cart,
    };
    use crate::getset::GetSet;
    cpu.pc = 0xC000;
    let mut cpu_cyc = 0;
    let mut ppu_cyc = 0;
    for _ in 0..100 {
        let inst = cpu_map.get(cpu.pc);
        println!(
            "{:04X} {:2X}    A:{:02X} X:{:02X} Y:{:02X} P:{:02X} SP:{:02X} PPU:{:3},{:3} CYC:{}",
            cpu.pc, inst, cpu.acc, cpu.x, cpu.y, cpu.p, cpu.s, 0, 0, cpu_cyc,
        );
        // run an instruction
        cpu_cyc += cpu.run_instruction(&mut cpu_map) as usize;
        ppu_cyc += cpu_map.ppu.run_instruction(&mut ppu_memory) as usize;
    }
}
