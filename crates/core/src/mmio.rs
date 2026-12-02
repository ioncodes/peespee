mod addr;

use std::collections::HashMap;

pub use addr::Address;

const SCRATCHPAD_SIZE: usize = 0x4000;
const VIDEO_MEMORY_SIZE: usize = 0x20_0000;
const MAIN_MEMORY_SIZE: usize = 0x200_0000;
const EXCEPTION_VECTORS_SIZE: usize = 0x10_0000;

const SCRATCHPAD_ADDR: u32 = 0x0001_0000;
pub const VRAM_ADDR: u32 = 0x0400_0000;
pub const MAIN_MEMORY_ADDR: u32 = 0x0800_0000;
const EXCEPTION_VECTORS_ADDR: u32 = 0x1fc0_0000;

const SCRATCHPAD_END: u32 = SCRATCHPAD_ADDR + SCRATCHPAD_SIZE as u32;
const VRAM_END: u32 = VRAM_ADDR + VIDEO_MEMORY_SIZE as u32;
const MAIN_MEMORY_END: u32 = MAIN_MEMORY_ADDR + MAIN_MEMORY_SIZE as u32;
const EXCEPTION_VECTORS_END: u32 = EXCEPTION_VECTORS_ADDR + EXCEPTION_VECTORS_SIZE as u32;

const PHYSICAL_ADDRESS_MASK: u32 = 0x3fff_ffff;

pub struct Mmio {
    scratchpad: Vec<u8>,
    video_memory: Vec<u8>,
    main_memory: Vec<u8>,
    exception_vectors: Vec<u8>,
    io_readback: HashMap<u32, u8>,
}

impl Mmio {
    pub fn new() -> Self {
        Self {
            scratchpad: vec![0; SCRATCHPAD_SIZE],
            video_memory: vec![0; VIDEO_MEMORY_SIZE],
            main_memory: vec![0; MAIN_MEMORY_SIZE],
            exception_vectors: vec![0; EXCEPTION_VECTORS_SIZE],
            io_readback: HashMap::new(),
        }
    }
}

impl Mmio {
    // the backing memory from addr to the end of its region, None for MMIO
    fn memory(&self, addr: impl Into<Address>) -> Option<&[u8]> {
        let addr = u32::from(addr.into()) & PHYSICAL_ADDRESS_MASK;
        let (memory, base) = match addr {
            SCRATCHPAD_ADDR..SCRATCHPAD_END => (&self.scratchpad, SCRATCHPAD_ADDR),
            VRAM_ADDR..VRAM_END => (&self.video_memory, VRAM_ADDR),
            MAIN_MEMORY_ADDR..MAIN_MEMORY_END => (&self.main_memory, MAIN_MEMORY_ADDR),
            EXCEPTION_VECTORS_ADDR..EXCEPTION_VECTORS_END => {
                (&self.exception_vectors, EXCEPTION_VECTORS_ADDR)
            }
            _ => return None,
        };
        Some(&memory[(addr - base) as usize..])
    }

    fn memory_mut(&mut self, addr: impl Into<Address>) -> Option<&mut [u8]> {
        let addr = u32::from(addr.into()) & PHYSICAL_ADDRESS_MASK;
        let (memory, base) = match addr {
            SCRATCHPAD_ADDR..SCRATCHPAD_END => (&mut self.scratchpad, SCRATCHPAD_ADDR),
            VRAM_ADDR..VRAM_END => (&mut self.video_memory, VRAM_ADDR),
            MAIN_MEMORY_ADDR..MAIN_MEMORY_END => (&mut self.main_memory, MAIN_MEMORY_ADDR),
            EXCEPTION_VECTORS_ADDR..EXCEPTION_VECTORS_END => {
                (&mut self.exception_vectors, EXCEPTION_VECTORS_ADDR)
            }
            _ => return None,
        };
        Some(&mut memory[(addr - base) as usize..])
    }

    fn read_io(&self, addr: impl Into<Address>) -> u8 {
        let addr = u32::from(addr.into()) & PHYSICAL_ADDRESS_MASK;
        match addr {
            0x1c00_0000..=0x1fbf_ffff | 0x1fd0_0000..=0x1fd0_ffff => {
                tracing::error!("MMIO read8 at address {:08x}", addr);
                self.io_readback.get(&addr).copied().unwrap_or(0)
            }
            _ => unreachable!("Invalid read8 address {:08x}", addr),
        }
    }

    fn write_io(&mut self, addr: impl Into<Address>, value: u8) {
        let addr = u32::from(addr.into()) & PHYSICAL_ADDRESS_MASK;
        match addr {
            0x1c00_0000..=0x1fbf_ffff | 0x1fd0_0000..=0x1fd0_ffff => {
                tracing::error!("MMIO write8 at address {:08x} = {:02x}", addr, value);
                self.io_readback.insert(addr, value);
            }
            _ => unreachable!("Invalid write8 address {:08x}", addr),
        }
    }
}

impl Memory for Mmio {
    fn read(&self, addr: impl Into<Address>, buffer: &mut [u8]) {
        if buffer.is_empty() {
            return;
        }

        buffer.copy_from_slice(&self.memory(addr).unwrap()[..buffer.len()]);
    }

    fn write(&mut self, addr: impl Into<Address>, buffer: &[u8]) {
        if buffer.is_empty() {
            return;
        }

        self.memory_mut(addr).unwrap()[..buffer.len()].copy_from_slice(buffer);
    }

    fn read8(&self, addr: impl Into<Address>) -> u8 {
        let addr = u32::from(addr.into()) & PHYSICAL_ADDRESS_MASK;
        match self.memory(addr) {
            Some(memory) => memory[0],
            None => self.read_io(addr),
        }
    }

    fn write8(&mut self, addr: impl Into<Address>, value: u8) {
        let addr = u32::from(addr.into()) & PHYSICAL_ADDRESS_MASK;
        match self.memory_mut(addr) {
            Some(memory) => memory[0] = value,
            None => self.write_io(addr, value),
        }
    }

    fn read16(&self, addr: impl Into<Address>) -> u16 {
        let addr = u32::from(addr.into()) & PHYSICAL_ADDRESS_MASK;
        match self.memory(addr) {
            Some(memory) => u16::from_le_bytes([memory[0], memory[1]]),
            None => u16::from_le_bytes(std::array::from_fn(|offset| {
                self.read_io(addr + offset as u32)
            })),
        }
    }

    fn write16(&mut self, addr: impl Into<Address>, value: u16) {
        let addr = u32::from(addr.into()) & PHYSICAL_ADDRESS_MASK;
        match self.memory_mut(addr) {
            Some(memory) => memory[..2].copy_from_slice(&value.to_le_bytes()),
            None => {
                for (offset, byte) in value.to_le_bytes().into_iter().enumerate() {
                    self.write_io(addr + offset as u32, byte);
                }
            }
        }
    }

    fn read32(&self, addr: impl Into<Address>) -> u32 {
        let addr = u32::from(addr.into()) & PHYSICAL_ADDRESS_MASK;
        match self.memory(addr) {
            Some(memory) => u32::from_le_bytes([memory[0], memory[1], memory[2], memory[3]]),
            None => u32::from_le_bytes(std::array::from_fn(|offset| {
                self.read_io(addr + offset as u32)
            })),
        }
    }

    fn write32(&mut self, addr: impl Into<Address>, value: u32) {
        let addr = u32::from(addr.into()) & PHYSICAL_ADDRESS_MASK;
        match self.memory_mut(addr) {
            Some(memory) => memory[..4].copy_from_slice(&value.to_le_bytes()),
            None => {
                for (offset, byte) in value.to_le_bytes().into_iter().enumerate() {
                    self.write_io(addr + offset as u32, byte);
                }
            }
        }
    }
}

pub trait Memory {
    fn read(&self, addr: impl Into<Address>, buffer: &mut [u8]);
    fn write(&mut self, addr: impl Into<Address>, buffer: &[u8]);
    fn read8(&self, addr: impl Into<Address>) -> u8;
    fn write8(&mut self, addr: impl Into<Address>, value: u8);
    fn read16(&self, addr: impl Into<Address>) -> u16;
    fn write16(&mut self, addr: impl Into<Address>, value: u16);
    fn read32(&self, addr: impl Into<Address>) -> u32;
    fn write32(&mut self, addr: impl Into<Address>, value: u32);

    fn fill(&mut self, addr: impl Into<Address>, size: usize, value: u8) {
        self.write(addr.into(), &vec![value; size]);
    }

    fn copy(&mut self, dst: impl Into<Address>, src: impl Into<Address>, size: usize) {
        let mut buffer = vec![0; size];
        self.read(src.into(), &mut buffer);
        self.write(dst.into(), &buffer);
    }
}
