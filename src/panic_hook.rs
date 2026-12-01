// Panic hook
//
// Requirements for the panic messages:
//  - no restart loop
//  - line number should be shown
//  - proper message should be shown
//
// The default 'panic_abort' handler does 2/3, but keeps reset-looping. To prevent that, we
// attach a hook of our own.
//
// Note: Based on docs, this should work both on "abort" and "unwind" panic policies.
//
use std::panic::PanicHookInfo;
use esp_idf_svc::sys;

pub fn set_panic_hook() {
    std::panic::set_hook(Box::new(panic_hook));
}

fn panic_hook(info: &PanicHookInfo) -> () /* !*/ {
    // ROM 'print' is slightly safer to use than 'log::error!'; both should work.
    {
        let mut buf = [0u8; 512];
        let mut w = BufWriter::new(&mut buf);

        let _ = write!(w, "🛑PANIC: {}\n\n", info);  // "panicked at {file:line:column}"
        let msg = w.as_c_str();

        // Pass the message as an argument, never as the format: a '%' in it would otherwise be
        // interpreted by printf.
        unsafe {
            sys::esp_rom_printf(c"%s".as_ptr(), msg);
        }
        // ESP-IDF function that prints mere memory addresses; espflash should convert those to
        // 'file:line:column' references.
        unsafe {
            sys::esp_backtrace_print(100);
        }
    }

    // Do not reboot
    loop {
        unsafe { sys::vTaskDelay(1000) };
    }
}

use core::ffi::c_char;
use core::fmt::{self, Write};

/// Fixed-size, allocation-free writer that silently truncates. The last byte of 'buf' is always
/// kept for the terminating NUL, so the result is a valid C string even when truncated.
struct BufWriter<'a> {
    buf: &'a mut [u8],
    pos: usize,
}

impl<'a> BufWriter<'a> {
    fn new(buf: &'a mut [u8]) -> Self {
        assert!(!buf.is_empty());
        Self { buf, pos: 0 }
    }

    /// NUL-terminate what has been written so far, and return it as a C string pointer.
    fn as_c_str(&mut self) -> *const c_char {
        self.buf[self.pos] = 0;
        self.buf.as_ptr() as *const c_char
    }
}

impl<'a> Write for BufWriter<'a> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let bytes = s.as_bytes();
        let space = (self.buf.len() - 1).saturating_sub(self.pos);  // remaining bytes, excluding the NUL slot
        let n = bytes.len().min(space); // truncate to 'buf'
        self.buf[self.pos..self.pos + n].copy_from_slice(&bytes[..n]);
        self.pos += n;
        Ok(())
    }
}
