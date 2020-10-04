use crate::cartridge::CartridgePpuView;
use crate::getset::GetSet;
use crate::memory::Memory;

pub struct PpuMap<'a> {
    ram: &'a mut Memory,
    cart: CartridgePpuView<'a>,
}

impl<'a> PpuMap<'a> {
    pub fn new(ram: &'a mut Memory, cart: CartridgePpuView<'a>) -> Self {
        Self { ram, cart }
    }
}

impl<'a> GetSet for PpuMap<'a> {
    fn get(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x1FFF => self.cart.get(addr),
            0x2000..=0x2FFF => self.ram.get(addr),
            0x3000..=0x3EFF => self.ram.get(addr - 0x1000), // mirror
            0x3F00..=0x3FFF => todo!("Palette RAM index get"),
            _ => unreachable!(),
        }
    }

    fn set(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x1FFF => unreachable!("Maybe?"),
            0x2000..=0x2FFF => self.ram.set(addr, val),
            0x3000..=0x3Eff => self.ram.set(addr - 0x1000, val), // mirror
            0x3F00..=0x3FFF => todo!("Palette RAM index set"),
            _ => unreachable!(),
        }
    }
}
