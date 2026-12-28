pub struct Memory {}

pub enum FetchError {
    UnalignedAccess,
}

impl Memory {
    pub fn get8(&self, _addr: u32) -> Result<u8, FetchError> {
        todo!();
    }
    pub fn get16(&self, _addr: u32) -> Result<u8, FetchError> {
        todo!();
    }
    pub fn get32(&self, _addr: u32) -> Result<u32, FetchError> {
        todo!();
    }
    pub fn put8(&self, _addr: u32, _val: u8) -> Result<(), FetchError> {
        todo!();
    }
    pub fn put16(&self, _addr: u32, _val: u16) -> Result<(), FetchError> {
        todo!();
    }
    pub fn put32(&self, _addr: u32, _val: u32) -> Result<(), FetchError> {
        todo!();
    }
}
