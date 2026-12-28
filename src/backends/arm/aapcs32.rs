//! Module implementing AAPCS32, a Callable and Searchable complying with ARM's 32-bit calling
//! convention.
//!
//! This is good for searching for pure leaf AAPCS32 functions that take at least one argument and
//! return at least one thing.

use crate::RunResult;
use crate::backends::armv4t::Instruction;
use crate::test::{Parameters, ReturnValue};

/// Searches for functions complying to the Aapcs32 calling convention
#[derive(Clone)]
pub struct Aapcs32<Input: Parameters, Output: ReturnValue> {
    seq: crate::Sequence<Instruction>,
    args: std::cell::Cell<Option<usize>>,
    vals: std::cell::Cell<Option<usize>>,
    _phantom_data: std::marker::PhantomData<(Input, Output)>,
}

impl<Input: Parameters, Output: ReturnValue> From<crate::Sequence<Instruction>>
    for Aapcs32<Input, Output>
{
    fn from(seq: crate::Sequence<Instruction>) -> Self {
        Self {
            seq,
            args: Default::default(),
            vals: Default::default(),
            _phantom_data: Default::default(),
        }
    }
}

impl<Input: Parameters, Output: ReturnValue> std::fmt::Display for Aapcs32<Input, Output> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", self.seq)
    }
}

impl<Input: Parameters, Output: ReturnValue> std::fmt::Debug for Aapcs32<Input, Output> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{:?}", self.seq)
    }
}

impl<Input: Parameters, Output: ReturnValue> crate::Callable<Input, Output>
    for Aapcs32<Input, Output>
{
    fn call(&self, parameters: Input) -> RunResult<Output> {
        let mut runner = Aapcs32Runner::default();
        parameters.put(&mut runner)?;
        self.args.set(Some(runner.arg));
        runner.call_subroutine(&self.seq)?;
        let result = Output::get(&mut runner);
        self.vals.set(Some(runner.val));
        result
    }
}

impl<Input: Parameters, Output: ReturnValue> crate::Traverse for Aapcs32<Input, Output> {
    fn increment(&mut self) {
        self.seq.increment();
    }
    fn mutate(&mut self) {
        self.seq.mutate();
    }
    fn from_bytes(bytes: &[u8]) -> Option<Self> {
        Some(Self {
            seq: crate::Sequence::<Instruction>::from_bytes(bytes)?,
            _phantom_data: Default::default(),
            args: Default::default(),
            vals: Default::default(),
        })
    }
}

impl<Input: Parameters, Output: ReturnValue> Default for Aapcs32<Input, Output> {
    fn default() -> Self {
        Self {
            seq: crate::Sequence::<Instruction>::first(),
            _phantom_data: Default::default(),
            args: Default::default(),
            vals: Default::default(),
        }
    }
}

/// A basic emulator
pub struct Aapcs32Runner {
    /// The emulated system CPU
    pub cpu: crate::backends::arm::emulator::Cpu,

    pub arg: usize,
    pub val: usize,
}

impl Default for Aapcs32Runner {
    fn default() -> Self {
        Self {
            cpu: crate::backends::arm::emulator::Cpu::new(
                     crate::backends::arm::emulator::RegisterFile::default(),
                     crate::backends::arm::emulator::Memory::default(),
                 ),
                 arg: 0,
                 val: 0,
        }
    }
}

impl crate::test::TakeParameters for Aapcs32Runner {
    fn put_bool(&mut self, v: bool) -> RunResult<()> {
        self.put_argument(v as u32)
    }
    fn put_i8(&mut self, v: i8) -> RunResult<()> {
        self.put_argument(v as i32 as u32)
    }
    fn put_u8(&mut self, v: u8) -> RunResult<()> {
        self.put_argument(v as u32)
    }
    fn put_i16(&mut self, v: i16) -> RunResult<()> {
        self.put_argument(v as i32 as u32)
    }
    fn put_u16(&mut self, v: u16) -> RunResult<()> {
        self.put_argument(v as u32)
    }
    fn put_i32(&mut self, v: i32) -> RunResult<()> {
        self.put_argument(v as u32)
    }
    fn put_u32(&mut self, v: u32) -> RunResult<()> {
        self.put_argument(v)
    }
    fn put_f32(&mut self, v: f32) -> RunResult<()> {
        self.put_argument(v.to_bits())
    }
}

impl crate::test::GetReturnValues for Aapcs32Runner {
    fn get_bool(&mut self) -> RunResult<bool> {
        Ok(self.get_value()? != 0)
    }
    fn get_i8(&mut self) -> RunResult<i8> {
        Ok(self.get_value()? as i8)
    }
    fn get_u8(&mut self) -> RunResult<u8> {
        Ok(self.get_value()? as u8)
    }
    fn get_i16(&mut self) -> RunResult<i16> {
        Ok(self.get_value()? as i16)
    }
    fn get_u16(&mut self) -> RunResult<u16> {
        Ok(self.get_value()? as u16)
    }
    fn get_u32(&mut self) -> RunResult<u32> {
        self.get_value()
    }
    fn get_i32(&mut self) -> RunResult<i32> {
        Ok(self.get_value()? as i32)
    }
    fn get_f32(&mut self) -> RunResult<f32> {
        Ok(self.get_value()? as f32)
    }
}

impl Aapcs32Runner {
    pub fn call_subroutine(&mut self, subroutine: &crate::Sequence<Instruction>) -> RunResult<()> {
        use crate::RunError;
        use crate::backends::arm::emulator::Cpu;
        use unarm::Reg;

        // Write the subroutine to the beginning of the emulated CPU's address space
        for (address, instruction) in subroutine.iter().enumerate() {
            self.cpu
                .put32((address << 2).try_into().unwrap(), instruction.0);
        }

        const RETURN_ADDRESS: u32 = 0x5678;
        const BOTTOM_OF_STACK: u32 = 0x1000;

        self.cpu.register_set(Reg::Pc, 0);
        self.cpu.register_set(Reg::Sp, BOTTOM_OF_STACK);
        self.cpu.register_set(Reg::Lr, RETURN_ADDRESS);

        let end_of_subroutine = subroutine.to_bytes().len() as u32;

        for _ in 0..10000 {
            let pc = self.cpu.register_get(Reg::Pc)?;
            let sp = self.cpu.register_get(Reg::Sp)?;

            if pc == RETURN_ADDRESS && sp == BOTTOM_OF_STACK {
                // Expected values for PC and SP mean that the subroutine has returned
                return Ok(());
            }
            if sp < BOTTOM_OF_STACK {
                // Stack underflow; this is not going to go well.
                return Err(RunError::RanAmok);
            }
            if pc >= end_of_subroutine {
                // the program counter is out of bounds; the subroutine seems to have run amok
                return Err(RunError::RanAmok);
            }
            self.cpu.single_step()?;
        }

        Err(crate::RunError::RanAmok)
    }
    fn put_argument(&mut self, arg: u32) -> RunResult<()> {
        use unarm::Reg;
        const REGS: [Reg;4] = [Reg::R0, Reg::R1,Reg::R2,Reg::R3];
        let r = if (0..5).contains(&self.arg) {
            self.cpu.register_set(REGS[self.arg], arg);
            Ok(())
        } else {
            Err(crate::RunError::TooManyArguments)
        };
        self.arg += 1;
        r
    }
    fn get_value(&mut self) -> RunResult<u32> {
        let r = match self.val {
            0 => Ok(self.cpu.register_get(unarm::Reg::R0)?),
            1 => Ok(self.cpu.register_get(unarm::Reg::R1)?),
            _ => Err(crate::RunError::TooManyReturnValues),
        };
        self.val += 1;
        r
    }
}
