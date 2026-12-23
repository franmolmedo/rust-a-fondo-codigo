#![no_std]
#![forbid(unsafe_code)]

#[cfg(test)]
extern crate std;

use core::fmt;

use portable_core::{ByteSink, Ring, flush_to};

pub struct Outbox<S, const N: usize> {
    queue: Ring<u8, N>,
    sink: S,
}

impl<S: ByteSink, const N: usize> Outbox<S, N> {
    pub const fn new(sink: S) -> Self {
        const { assert!(N > 0, "the queue needs room for one byte") };
        Self {
            queue: Ring::new(),
            sink,
        }
    }

    pub fn finish(&mut self) {
        while !self.queue.is_empty() {
            self.send_available();
        }
    }

    fn send_available(&mut self) {
        let _ = flush_to(&mut self.queue, &mut self.sink);
        core::hint::spin_loop();
    }
}

impl<S: ByteSink, const N: usize> fmt::Write for Outbox<S, N> {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        for byte in text.bytes() {
            while self.queue.push(byte).is_err() {
                self.send_available();
            }
        }
        Ok(())
    }
}

pub fn write_inventory(output: &mut impl fmt::Write, items: &[(&str, u32)]) -> fmt::Result {
    for (name, quantity) in items {
        writeln!(output, "{name},{quantity}")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::vec::Vec;

    struct Sometimes<'a> {
        ready: bool,
        received: &'a mut Vec<u8>,
    }

    impl ByteSink for Sometimes<'_> {
        type Error = ();

        fn send(&mut self, byte: u8) -> Result<(), ()> {
            self.ready = !self.ready;
            if self.ready {
                self.received.push(byte);
                Ok(())
            } else {
                Err(())
            }
        }
    }

    #[test]
    fn a_busy_device_receives_every_byte_in_order() {
        let mut received = Vec::new();
        let mut outbox = Outbox::<_, 4>::new(Sometimes {
            ready: false,
            received: &mut received,
        });
        write_inventory(&mut outbox, &[("cable", 7), ("adaptador", 4)]).unwrap();
        outbox.finish();
        assert_eq!(received, b"cable,7\nadaptador,4\n");
    }
}
