use crate::cartridge::Cartridge;
use crate::cpu::cpu::Cpu;
use crate::ppu::ppu::Ppu;

struct Nes {
	cart: Option<Cartridge>,

	cpu_ram: [u8; 0x800],
	ppu_ram: [u8; 0x4000],

	cpu: Cpu,
	ppu: Ppu,
}

impl Nes {
	fn new(&mut self) -> Self {
		Self {
			cart: None,
			cpu_ram: [0u8; 0x800],
			ppu_ram: [0u8; 0x4000],

			cpu: Cpu::new(),
			ppu: Ppu::new(),
		}
	}

	fn step(&mut self) {
		let cpu_cyc = self.run_instruction();
		self.run_ppu(3 * cpu_cyc);
	}
}

impl Nes {
	fn cpu_read(&mut self, addr: u16) -> u8 { unimplemented!() }
	fn cpu_write(&mut self, addr: u16, v: u8) { unimplemented!() } 
}

impl Nes {
	fn ppu_read(&mut self, addr: u16) -> u8 { unimplemented!() }
	fn ppu_write(&mut self, addr: u16, v: u8) { unimplemented!() } 
}