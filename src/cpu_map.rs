use crate::cartridge::CartridgeCpuView;
use crate::getset::GetSet;
use crate::memory::Memory;
use crate::ppu::ppu::Ppu;

pub struct CpuMap<'a> {
    ram: &'a mut Memory,
    ppu: &'a mut Ppu,
    cart: CartridgeCpuView<'a>,
}

impl<'a> CpuMap<'a> {
    pub fn new(ram: &'a mut Memory, ppu: &'a mut Ppu, cart: CartridgeCpuView<'a>) -> Self {
        Self { ram, ppu, cart }
    }
}

impl<'a> GetSet for CpuMap<'a> {
    fn get(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x1FFF => self.ram.get(addr & 0x7FF),
            0x2000..=0x3FFF => self.ppu.get(addr & 0x7 | 0x2000),
            0x4000..=0x4017 => unimplemented!(),
            0x4018..=0x401F => unimplemented!(),
            0x4020..=0xFFFF => self.cart.get(addr),
            _ => unreachable!(),
        }
    }

    fn set(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x1FFF => self.ram.set(addr, val),
            0x2000..=0x3FFF => self.ppu.set(addr, val),
            0x4000..=0x4017 => unimplemented!(),
            0x4018..=0x401F => unimplemented!(),
            0x4020..=0xFFFF => self.cart.set(addr, val),
            _ => unreachable!(),
        }
    }
}
