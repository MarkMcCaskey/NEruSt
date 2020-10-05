use crate::cartridge::Cartridge;
use crate::cpu::cpu::Cpu;
use crate::ppu::ppu::Ppu;

pub struct Nes {
    cart: Cartridge,

    cpu_ram: [u8; 0x800],
    ppu_ram: [u8; 0x4000],

    pub cpu: Cpu,
    ppu: Ppu,
}

impl Nes {
    pub fn new(cart: Cartridge) -> Self {
        Self {
            cart,
            cpu_ram: [0u8; 0x800],
            ppu_ram: [0u8; 0x4000],

            cpu: Cpu::new(),
            ppu: Ppu::new(),
        }
    }

    pub fn step(&mut self) {
        // run cpu
        let cpu_cyc = self.step_cpu() as usize;

        // run ppu
        let vblank = self.step_ppu(3 * cpu_cyc as u8);
        if vblank {
            self.cpu.nmi();
        }
    }
}

impl Nes {
    pub fn cpu_read(&mut self, addr: u16) -> u8 {
        unimplemented!()
    }
    pub fn cpu_write(&mut self, addr: u16, v: u8) {
        unimplemented!()
    }
}

impl Nes {
    pub fn ppu_read(&mut self, addr: u16) -> u8 {
        unimplemented!()
    }
    pub fn ppu_write(&mut self, addr: u16, v: u8) {
        unimplemented!()
    }
}
