use std::collections::HashMap;

#[derive(Default)]
pub struct Memory(HashMap<u32, u8>);

#[derive(Debug)]
pub enum MemoryError {
    UnalignedAccess,
    UninitializedLocation,
}

fn align16(address: u32) -> Result<(), MemoryError> {
    if address & 0x01 != 0 {
        Err(MemoryError::UnalignedAccess)
    } else {
        Ok(())
    }
}

fn align32(address: u32) -> Result<(), MemoryError> {
    if address & 0x01 != 0 {
        Err(MemoryError::UnalignedAccess)
    } else {
        Ok(())
    }
}

#[allow(dead_code)]
impl Memory {
    pub fn get8(&self, addr: u32) -> Result<u8, MemoryError> {
        if let Some(value) = self.0.get(&addr) {
            Ok(*value)
        } else {
            Err(MemoryError::UninitializedLocation)
        }
    }
    pub fn get16(&self, addr: u32) -> Result<u16, MemoryError> {
        align16(addr)?;
        Ok(u16::from_le_bytes([self.get8(addr)?, self.get8(addr + 1)?]))
    }
    pub fn get32(&self, addr: u32) -> Result<u32, MemoryError> {
        align32(addr)?;
        Ok(u32::from_le_bytes([
            self.get8(addr)?,
            self.get8(addr + 1)?,
            self.get8(addr + 2)?,
            self.get8(addr + 3)?,
        ]))
    }
    pub fn put8(&mut self, addr: u32, val: u8) -> Result<(), MemoryError> {
        self.0.insert(addr, val);
        Ok(())
    }
    pub fn put16(&mut self, addr: u32, val: u16) -> Result<(), MemoryError> {
        align16(addr)?;
        for (offs, byte) in val.to_le_bytes().iter().enumerate() {
            self.put8(addr + (offs as u32), *byte)?;
        }
        Ok(())
    }
    pub fn put32(&mut self, addr: u32, val: u32) -> Result<(), MemoryError> {
        align32(addr)?;
        for (offs, byte) in val.to_le_bytes().iter().enumerate() {
            self.put8(addr + (offs as u32), *byte)?;
        }
        Ok(())
    }
}
