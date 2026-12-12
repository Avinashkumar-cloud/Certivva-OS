//! 16550 UART serial driver for COM1 (`0x3F8`).

use core::arch::asm;
use core::fmt;
use core::hint::spin_loop;
use core::sync::atomic::{AtomicBool, Ordering};

const COM1_PORT: u16 = 0x3F8;
const TX_WAIT_LIMIT: usize = 100_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SerialError {
    LoopbackFailed,
}

struct SpinLock {
    locked: AtomicBool,
}

impl SpinLock {
    const fn new() -> Self {
        Self {
            locked: AtomicBool::new(false),
        }
    }

    fn lock(&self) {
        while self
            .locked
            .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            spin_loop();
        }
    }

    fn unlock(&self) {
        self.locked.store(false, Ordering::Release);
    }
}

static SERIAL_LOCK: SpinLock = SpinLock::new();
static SERIAL_READY: AtomicBool = AtomicBool::new(false);

#[inline]
unsafe fn outb(port: u16, val: u8) {
    // SAFETY: Caller guarantees `port` is a valid x86 I/O port for Ring 0 UART access.
    unsafe {
        asm!("out dx, al", in("dx") port, in("al") val, options(nomem, nostack, preserves_flags));
    }
}

#[inline]
unsafe fn inb(port: u16) -> u8 {
    let val: u8;
    // SAFETY: Caller guarantees `port` is a valid x86 I/O port for Ring 0 UART access.
    unsafe {
        asm!("in al, dx", out("al") val, in("dx") port, options(nomem, nostack, preserves_flags));
    }
    val
}

/// Initializes COM1 (`0x3F8`) at 115200 baud, 8N1, with FIFO enabled and loopback self-test.
pub fn init() -> Result<(), SerialError> {
    SERIAL_LOCK.lock();
    // SAFETY: Standard PC16550D COM1 port offsets (`0x3F8..0x3FF`) accessed in Ring 0.
    let res = unsafe {
        outb(COM1_PORT + 1, 0x00); // Disable interrupts
        outb(COM1_PORT + 3, 0x80); // Enable DLAB
        outb(COM1_PORT, 0x01); // Divisor low = 1 (115200 baud)
        outb(COM1_PORT + 1, 0x00); // Divisor high = 0
        outb(COM1_PORT + 3, 0x03); // 8 bits, no parity, 1 stop bit, DLAB=0
        outb(COM1_PORT + 2, 0xC7); // Enable FIFO, clear, 14-byte threshold
        outb(COM1_PORT + 4, 0x0B); // IRQs enabled, RTS/DSR set

        // Loopback self-test
        outb(COM1_PORT + 4, 0x1E);
        outb(COM1_PORT, 0xAE);
        if inb(COM1_PORT) != 0xAE {
            Err(SerialError::LoopbackFailed)
        } else {
            // Normal operation mode
            outb(COM1_PORT + 4, 0x0F);
            SERIAL_READY.store(true, Ordering::Release);
            Ok(())
        }
    };
    SERIAL_LOCK.unlock();
    res
}

fn write_byte_unlocked(byte: u8) {
    if byte == b'\n' {
        write_raw_byte_unlocked(b'\r');
    }
    write_raw_byte_unlocked(byte);
}

fn write_raw_byte_unlocked(byte: u8) {
    for _ in 0..TX_WAIT_LIMIT {
        // SAFETY: Reading COM1 Line Status Register (`0x3FD`) in Ring 0.
        let lsr = unsafe { inb(COM1_PORT + 5) };
        if (lsr & 0x20) != 0 {
            // SAFETY: Transmitter holding register is empty; writing byte to `0x3F8`.
            unsafe { outb(COM1_PORT, byte) };
            return;
        }
        spin_loop();
    }
}

pub struct SerialWriter;

impl fmt::Write for SerialWriter {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for b in s.bytes() {
            write_byte_unlocked(b);
        }
        Ok(())
    }
}

/// Prints formatted arguments to COM1 if initialized.
pub fn write_fmt(args: fmt::Arguments<'_>) {
    if !SERIAL_READY.load(Ordering::Acquire) {
        return;
    }
    SERIAL_LOCK.lock();
    let _ = fmt::Write::write_fmt(&mut SerialWriter, args);
    SERIAL_LOCK.unlock();
}
