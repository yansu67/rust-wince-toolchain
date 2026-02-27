//! # Minimal Formatting Utilities for `no_std`
//!
//! Provides UTF-8 to UTF-16 conversion and simple formatting helpers
//! needed for interacting with Windows CE wide-string APIs.

extern crate alloc;
use alloc::vec::Vec;

// =============================================================================
// UTF-16 Wide String Conversion
// =============================================================================

/// Convert a Rust `&str` (UTF-8) to a null-terminated UTF-16 wide string.
///
/// Windows CE APIs exclusively use UTF-16 (wide) strings. This function
/// converts standard Rust strings to the format expected by CE APIs.
///
/// # Example
/// ```
/// let wide = to_wide_null("Hello CE");
/// // wide is now: [72, 101, 108, 108, 111, 32, 67, 69, 0]
/// ```
pub fn to_wide_null(s: &str) -> Vec<u16> {
    let mut wide: Vec<u16> = Vec::with_capacity(s.len() + 1);
    for c in s.chars() {
        let mut buf = [0u16; 2];
        let encoded = c.encode_utf16(&mut buf);
        for &unit in encoded.iter() {
            wide.push(unit);
        }
    }
    wide.push(0); // null terminator
    wide
}

/// Convert a Rust `&str` to a UTF-16 wide string without null terminator.
pub fn to_wide(s: &str) -> Vec<u16> {
    let mut wide: Vec<u16> = Vec::with_capacity(s.len());
    for c in s.chars() {
        let mut buf = [0u16; 2];
        let encoded = c.encode_utf16(&mut buf);
        for &unit in encoded.iter() {
            wide.push(unit);
        }
    }
    wide
}

/// Convert a null-terminated UTF-16 wide string pointer to a Rust `String`.
///
/// # Safety
/// - `ptr` must point to a valid null-terminated UTF-16 string.
/// - The string must remain valid for the duration of this call.
pub unsafe fn from_wide_null(ptr: *const u16) -> alloc::string::String {
    if ptr.is_null() {
        return alloc::string::String::new();
    }
    let mut len = 0;
    while *ptr.add(len) != 0 {
        len += 1;
    }
    let slice = core::slice::from_raw_parts(ptr, len);
    alloc::string::String::from_utf16_lossy(slice)
}

// =============================================================================
// Integer to String Formatting (no_std compatible)
// =============================================================================

/// Format a u32 as a decimal string.
///
/// Uses a stack-allocated buffer to avoid heap allocation.
pub fn u32_to_str(value: u32) -> alloc::string::String {
    if value == 0 {
        return alloc::string::String::from("0");
    }
    let mut buf = [0u8; 10]; // max digits for u32 is 10
    let mut pos = buf.len();
    let mut v = value;
    while v > 0 {
        pos -= 1;
        buf[pos] = b'0' + (v % 10) as u8;
        v /= 10;
    }
    let s = core::str::from_utf8(&buf[pos..]).unwrap_or("?");
    alloc::string::String::from(s)
}

/// Format an i32 as a decimal string.
pub fn i32_to_str(value: i32) -> alloc::string::String {
    if value < 0 {
        let mut s = alloc::string::String::from("-");
        // Handle i32::MIN correctly
        if value == i32::MIN {
            s.push_str("2147483648");
        } else {
            s.push_str(&u32_to_str((-value) as u32));
        }
        s
    } else {
        u32_to_str(value as u32)
    }
}

/// Format a u32 as a hexadecimal string with "0x" prefix.
pub fn u32_to_hex(value: u32) -> alloc::string::String {
    const HEX_CHARS: &[u8; 16] = b"0123456789ABCDEF";
    let mut s = alloc::string::String::from("0x");
    if value == 0 {
        s.push('0');
        return s;
    }
    let mut started = false;
    for i in (0..8).rev() {
        let nibble = ((value >> (i * 4)) & 0xF) as usize;
        if nibble != 0 || started {
            s.push(HEX_CHARS[nibble] as char);
            started = true;
        }
    }
    s
}
