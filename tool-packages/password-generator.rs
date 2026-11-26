#![no_std]

use core::ptr;

const MAX_LENGTH: usize = 128;
const CHARACTER_GROUPS: [&[u8]; 4] = [
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZ",
    b"abcdefghijklmnopqrstuvwxyz",
    b"0123456789",
    b"!@#$%^&*_-+=?",
];
static mut OUTPUT: [u8; MAX_LENGTH] = [0; MAX_LENGTH];

#[link(wasm_import_module = "tio")]
extern "C" {
    fn random_byte() -> u32;
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    core::arch::wasm32::unreachable()
}

/// Generate from the selected character groups and return the result's WASM memory address.
#[no_mangle]
pub extern "C" fn generate_selected(selection: u32, length: usize) -> *const u8 {
    if !(1..=0b1111).contains(&selection) || !(8..=MAX_LENGTH).contains(&length) {
        return ptr::null();
    }

    let mut alphabet = [0; 128];
    let mut alphabet_length = 0;
    for (index, group) in CHARACTER_GROUPS.iter().enumerate() {
        if selection & (1 << index) != 0 {
            let end = alphabet_length + group.len();
            alphabet[alphabet_length..end].copy_from_slice(group);
            alphabet_length = end;
        }
    }

    let mut candidate = [0; MAX_LENGTH];
    // Reject the partial interval so every character index has equal probability.
    let limit = 256 - (256 % alphabet_length);
    loop {
        let mut groups = 0;
        for character in &mut candidate[..length] {
            *character = loop {
                let byte = unsafe { random_byte() } as usize;
                if byte < limit {
                    break alphabet[byte % alphabet_length];
                }
            };
            groups |= match *character {
                b'A'..=b'Z' => 0b0001,
                b'a'..=b'z' => 0b0010,
                b'0'..=b'9' => 0b0100,
                _ => 0b1000,
            };
        }
        if groups == selection {
            // A single WASM instance uses one buffer. The host reads it before the next call.
            let output = ptr::addr_of_mut!(OUTPUT).cast::<u8>();
            unsafe { ptr::copy_nonoverlapping(candidate.as_ptr(), output, length) };
            return output;
        }
    }
}
