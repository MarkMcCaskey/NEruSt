//! The Pixel Processing Unit.
//!
//! Used to draw to the screen.

use crate::getset::GetSet;

#[derive(Debug, Clone, Default)]
pub struct Ppu {
    /// 0x2000
    /// Write only
    control1: u8,

    /// 0x2001
    /// Write only
    control2: u8,

    /// 0x2002
    /// Read only
    status_register: u8,

    /// 0x2003
    /// Write only
    sprite_ram_address: u8,

    /// 0x2004
    /// Read/Write
    sprite_ram_data: u8,

    /// 0x4014 (does this belong here?)
    sprite_dma: u8,

    /// 0x2005
    /// first write
    ppu_background_scroll_x: u8,

    /// 0x2005
    /// second write
    ppu_background_scroll_y: u8,

    /// Keeps track of which byte is being written to.
    ppu_background_scroll_offset_byte: bool,

    /// 0x2006
    /// Write twice
    vram_address: u16,

    /// Keeps track of which byte is being written to.
    vram_address_byte: bool,

    /// 0x2007
    /// Read/Write
    vram_data: u8,
}

impl Ppu {
    /// Construct a `Ppu` in its starting state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Simulates a certain number of PPU cycles.
    /// Returns vblank.
    pub fn run_instruction(&mut self, cycles: u8) -> bool {
        false
    }
}

impl GetSet for Ppu {
    fn get(&mut self, address: u16) -> u8 {
        match address {
            0x2000 => unreachable!(),
            _ => unimplemented!(),
        }
    }
    /// It's undefined behavior to give an address that's not between
    /// 0x2000 and 0x3FFF inclusive.
    fn set(&mut self, address: u16, value: u8) {
        match address {
            0x2000 => self.control1 = value,
            _ => unreachable!(),
        }
    }
}
