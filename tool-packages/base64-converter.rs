#![no_std]

use core::ptr;

const PAGE_SIZE: usize = 65_536;
const MIN_HEAP_BASE: usize = 65_536;

const STANDARD_ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const URL_SAFE_ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

static mut HEAP_BASE: usize = 0;
static mut HEAP_PTR: usize = 0;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    core::arch::wasm32::unreachable()
}

/// Initialize the linear bump allocator above initial static/stack memory.
fn init_heap() -> usize {
    unsafe {
        if HEAP_BASE == 0 {
            let initial_bytes = core::arch::wasm32::memory_size(0) * PAGE_SIZE;
            let base = if initial_bytes > MIN_HEAP_BASE {
                initial_bytes
            } else {
                MIN_HEAP_BASE
            };
            HEAP_BASE = base;
            HEAP_PTR = base;
        }
        HEAP_BASE
    }
}

/// Linearly allocate `size` bytes (8-byte aligned), growing WASM memory as needed.
#[no_mangle]
pub extern "C" fn alloc(size: usize) -> *mut u8 {
    unsafe {
        init_heap();
        let aligned = match size.checked_add(7) {
            Some(value) => value & !7,
            None => return ptr::null_mut(),
        };
        let start = HEAP_PTR;
        let end = match start.checked_add(aligned) {
            Some(value) => value,
            None => return ptr::null_mut(),
        };
        let current_bytes = core::arch::wasm32::memory_size(0) * PAGE_SIZE;
        if end > current_bytes {
            let needed = end - current_bytes;
            let pages = match needed.checked_add(PAGE_SIZE - 1) {
                Some(value) => value / PAGE_SIZE,
                None => return ptr::null_mut(),
            };
            if core::arch::wasm32::memory_grow(0, pages) == usize::MAX {
                return ptr::null_mut();
            }
        }
        HEAP_PTR = end;
        start as *mut u8
    }
}

/// Reset the linear allocator pointer back to the heap base for reuse.
#[no_mangle]
pub extern "C" fn reset() {
    let base = init_heap();
    unsafe {
        HEAP_PTR = base;
    }
}

/// Encode raw bytes to standard Base64 (`url_safe == 0`) or unpadded URL-safe Base64 (`url_safe != 0`).
#[no_mangle]
pub extern "C" fn encode_base64(
    in_ptr: *const u8,
    in_len: usize,
    out_ptr: *mut u8,
    url_safe: u32,
) -> usize {
    if in_len == 0 || in_ptr.is_null() || out_ptr.is_null() {
        return 0;
    }

    let table = if url_safe != 0 {
        URL_SAFE_ALPHABET
    } else {
        STANDARD_ALPHABET
    };
    let input = unsafe { core::slice::from_raw_parts(in_ptr, in_len) };

    let mut i = 0usize;
    let mut o = 0usize;

    while i + 3 <= in_len {
        let b0 = input[i];
        let b1 = input[i + 1];
        let b2 = input[i + 2];
        unsafe {
            *out_ptr.add(o) = table[(b0 >> 2) as usize];
            *out_ptr.add(o + 1) = table[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize];
            *out_ptr.add(o + 2) = table[(((b1 & 0x0f) << 2) | (b2 >> 6)) as usize];
            *out_ptr.add(o + 3) = table[(b2 & 0x3f) as usize];
        }
        i += 3;
        o += 4;
    }

    match in_len - i {
        1 => {
            let b0 = input[i];
            unsafe {
                *out_ptr.add(o) = table[(b0 >> 2) as usize];
                *out_ptr.add(o + 1) = table[((b0 & 0x03) << 4) as usize];
                o += 2;
                if url_safe == 0 {
                    *out_ptr.add(o) = b'=';
                    *out_ptr.add(o + 1) = b'=';
                    o += 2;
                }
            }
        }
        2 => {
            let b0 = input[i];
            let b1 = input[i + 1];
            unsafe {
                *out_ptr.add(o) = table[(b0 >> 2) as usize];
                *out_ptr.add(o + 1) = table[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize];
                *out_ptr.add(o + 2) = table[((b1 & 0x0f) << 2) as usize];
                o += 3;
                if url_safe == 0 {
                    *out_ptr.add(o) = b'=';
                    o += 1;
                }
            }
        }
        _ => {}
    }

    o
}

#[inline]
fn decode_sextet(byte: u8) -> i8 {
    match byte {
        b'A'..=b'Z' => (byte - b'A') as i8,
        b'a'..=b'z' => (byte - b'a' + 26) as i8,
        b'0'..=b'9' => (byte - b'0' + 52) as i8,
        b'+' | b'-' => 62,
        b'/' | b'_' => 63,
        _ => -1,
    }
}

/// Decode standard or URL-safe Base64 (ignoring ASCII whitespace, optional `=` padding).
/// Returns decoded byte count, or `-1` on invalid input.
#[no_mangle]
pub extern "C" fn decode_base64(in_ptr: *const u8, in_len: usize, out_ptr: *mut u8) -> isize {
    if in_len == 0 {
        return 0;
    }
    if in_ptr.is_null() || out_ptr.is_null() {
        return -1;
    }

    let input = unsafe { core::slice::from_raw_parts(in_ptr, in_len) };
    let mut buf = [0u8; 4];
    let mut buf_len = 0usize;
    let mut pad_count = 0usize;
    let mut seen_pad = false;
    let mut finished = false;
    let mut o = 0usize;

    for &byte in input {
        if matches!(byte, b' ' | b'\t' | b'\r' | b'\n') {
            continue;
        }
        if byte == b'=' {
            if finished {
                return -1;
            }
            if !seen_pad {
                if buf_len < 2 {
                    return -1;
                }
                seen_pad = true;
            }
            pad_count += 1;
            buf_len += 1;
            if buf_len == 4 {
                unsafe {
                    if pad_count == 2 {
                        *out_ptr.add(o) = (buf[0] << 2) | (buf[1] >> 4);
                        o += 1;
                    } else {
                        *out_ptr.add(o) = (buf[0] << 2) | (buf[1] >> 4);
                        *out_ptr.add(o + 1) = (buf[1] << 4) | (buf[2] >> 2);
                        o += 2;
                    }
                }
                buf_len = 0;
                finished = true;
            }
            continue;
        }

        if finished || seen_pad {
            return -1;
        }

        let val = decode_sextet(byte);
        if val < 0 {
            return -1;
        }
        buf[buf_len] = val as u8;
        buf_len += 1;

        if buf_len == 4 {
            unsafe {
                *out_ptr.add(o) = (buf[0] << 2) | (buf[1] >> 4);
                *out_ptr.add(o + 1) = (buf[1] << 4) | (buf[2] >> 2);
                *out_ptr.add(o + 2) = (buf[2] << 6) | buf[3];
            }
            o += 3;
            buf_len = 0;
        }
    }

    if seen_pad && !finished {
        return -1;
    }

    match buf_len {
        0 => o as isize,
        1 => -1,
        2 => {
            unsafe {
                *out_ptr.add(o) = (buf[0] << 2) | (buf[1] >> 4);
            }
            (o + 1) as isize
        }
        3 => {
            unsafe {
                *out_ptr.add(o) = (buf[0] << 2) | (buf[1] >> 4);
                *out_ptr.add(o + 1) = (buf[1] << 4) | (buf[2] >> 2);
            }
            (o + 2) as isize
        }
        _ => -1,
    }
}
