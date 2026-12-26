// Native USB Serial/JTAG FIFO. Derived from newmodem's usb.rs (MIT).

use core::fmt;
use crate::radio::{clock, peek, poke};

const FIFO: usize = 0x6003_8000;
const STATE: usize = 0x6003_8004;
const ROOM: u32 = 1 << 1;
const WAITING: u32 = 1 << 2;
const FLUSH: u32 = 1;

pub struct Usb;

impl Usb {
    pub fn poll(&mut self) -> Option<u8> {
        (peek(STATE) & WAITING != 0).then(|| peek(FIFO) as u8)
    }
}

impl fmt::Write for Usb {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        for part in text.as_bytes().chunks(64) {
            let start = clock();
            while peek(STATE) & ROOM == 0 {
                if clock().wrapping_sub(start) > 160_000 {
                    return Err(fmt::Error);
                }
            }
            for &byte in part { poke(FIFO, byte as u32); }
            poke(STATE, peek(STATE) | FLUSH);
        }
        Ok(())
    }
}
