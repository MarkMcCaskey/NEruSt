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
            0x0000..=0x3FFF => self.cart.get(addr),
            _ => unreachable!(),
        }
    }

    fn set(&mut self, addr: u16, val: u8) {
        unreachable!("PPU should probably not be writing to the Cart (not verified in docs, maybe it's supposed to)");
    }
}
