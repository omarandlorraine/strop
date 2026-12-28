mod memory;
pub use memory::Memory;
pub use memory::MemoryError;

mod register_file;
pub use register_file::RegisterFile;
pub use register_file::RegisterError;

mod cpu;
pub use cpu::Cpu;

pub enum ExecutionError {
    ReadFromUnbackedMemory,
    ReadFromUninitializedRegister,
    ReadFromUninitializedMemory,
    UnalignedAccess,
    WrongModeBits,
    Breakpoint(u8),
    UndefinedInstruction,
}

impl From<RegisterError> for ExecutionError {
    fn from(e: RegisterError) -> Self {
        match e {
            RegisterError::UninitializedRegister => {
                Self::ReadFromUninitializedRegister
            }
            RegisterError::WrongModeBits => Self::WrongModeBits,
        }
    }
}

impl From<MemoryError> for ExecutionError {
    fn from(e: MemoryError) -> Self {
        match e {
            MemoryError::UnalignedAccess => Self::UnalignedAccess,
            MemoryError::UninitializedLocation => Self::ReadFromUninitializedMemory,
        }
    }
}
