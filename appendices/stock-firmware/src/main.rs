#![no_std]
#![no_main]

use cortex_m_rt::entry;
use cortex_m_semihosting::debug;
use panic_semihosting as _;
use portable_core::ByteSink;
use stock_firmware::{Outbox, write_inventory};

const UART0: *mut u32 = 0x4000_4000 as *mut u32;
const DATA: usize = 0;
const STATE: usize = 1;
const CONTROL: usize = 2;
const BAUD_DIVISOR: usize = 4;
const TRANSMIT_FULL: u32 = 1;
const TRANSMIT_ENABLE: u32 = 1;

struct Uart {
    registers: *mut u32,
}

struct Busy;

impl Uart {
    /// # Safety
    ///
    /// `registers` must be the base address of a CMSDK UART that nothing else uses.
    unsafe fn new(registers: *mut u32) -> Self {
        // SAFETY: the caller guarantees exclusive access to these device registers.
        unsafe {
            let uart = Self { registers };
            uart.register(BAUD_DIVISOR).write_volatile(16);
            uart.register(CONTROL).write_volatile(TRANSMIT_ENABLE);
            uart
        }
    }

    fn register(&self, index: usize) -> *mut u32 {
        self.registers.wrapping_add(index)
    }
}

impl ByteSink for Uart {
    type Error = Busy;

    fn send(&mut self, byte: u8) -> Result<(), Busy> {
        // SAFETY: `new` received exclusive access to a valid UART register block.
        unsafe {
            if self.register(STATE).read_volatile() & TRANSMIT_FULL != 0 {
                return Err(Busy);
            }
            self.register(DATA).write_volatile(byte.into());
        }
        Ok(())
    }
}

#[entry]
fn main() -> ! {
    // SAFETY: this is UART0 of the MPS2 AN386 board and only this program uses it.
    let uart = unsafe { Uart::new(UART0) };
    let mut outbox = Outbox::<_, 16>::new(uart);
    write_inventory(&mut outbox, &[("cable", 7), ("adaptador", 4)])
        .expect("the outbox accepts text");
    outbox.finish();
    debug::exit(debug::EXIT_SUCCESS);
    loop {
        cortex_m::asm::wfi();
    }
}
