//! # File I/O Example for Windows CE 6.0
//!
//! Demonstrates reading and writing files using the Windows CE API.
//!
//! ## Build
//! ```powershell
//! cargo +nightly build --example file_io --release
//! ```

#![no_std]
#![no_main]

extern crate alloc;
extern crate wince6;

use alloc::string::String;
use wince6::ce_api::*;
use wince6::fmt;

/// Write data to a file on the CE device.
fn write_file(path: &str, data: &[u8]) -> bool {
    let wide_path = fmt::to_wide_null(path);

    let handle = unsafe {
        CreateFileW(
            wide_path.as_ptr(),
            GENERIC_WRITE,
            0,
            core::ptr::null_mut(),
            CREATE_ALWAYS,
            FILE_ATTRIBUTE_NORMAL,
            NULL,
        )
    };

    if handle == INVALID_HANDLE_VALUE {
        return false;
    }

    let mut bytes_written: DWORD = 0;
    let success = unsafe {
        WriteFile(
            handle,
            data.as_ptr() as LPCVOID,
            data.len() as DWORD,
            &mut bytes_written,
            core::ptr::null_mut(),
        )
    };

    unsafe { CloseHandle(handle) };

    success != FALSE && bytes_written == data.len() as DWORD
}

/// Read data from a file on the CE device.
fn read_file(path: &str) -> Option<alloc::vec::Vec<u8>> {
    let wide_path = fmt::to_wide_null(path);

    let handle = unsafe {
        CreateFileW(
            wide_path.as_ptr(),
            GENERIC_READ,
            FILE_SHARE_READ,
            core::ptr::null_mut(),
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            NULL,
        )
    };

    if handle == INVALID_HANDLE_VALUE {
        return None;
    }

    // Get file size
    let size = unsafe { GetFileSize(handle, core::ptr::null_mut()) };
    if size == 0xFFFFFFFF {
        unsafe { CloseHandle(handle) };
        return None;
    }

    // Allocate buffer and read
    let mut buffer = alloc::vec![0u8; size as usize];
    let mut bytes_read: DWORD = 0;

    let success = unsafe {
        ReadFile(
            handle,
            buffer.as_mut_ptr() as LPVOID,
            size,
            &mut bytes_read,
            core::ptr::null_mut(),
        )
    };

    unsafe { CloseHandle(handle) };

    if success != FALSE {
        buffer.truncate(bytes_read as usize);
        Some(buffer)
    } else {
        None
    }
}

/// Application entry point.
#[no_mangle]
pub fn ce_main() -> i32 {
    let test_path = "\\Temp\\rust_test.txt";
    let test_data = b"Hello from Rust on Windows CE 6.0!\r\nThis file was created by Rust.\r\n";

    // Write test file
    if write_file(test_path, test_data) {
        message_box("File I/O", "File written successfully!");
    } else {
        let err = last_error();
        let mut msg = String::from("Failed to write file!\nError code: ");
        msg.push_str(&fmt::u32_to_str(err));
        message_box("Error", &msg);
        return 1;
    }

    // Read it back
    match read_file(test_path) {
        Some(data) => {
            let mut msg = String::from("Read ");
            msg.push_str(&fmt::u32_to_str(data.len() as u32));
            msg.push_str(" bytes:\n\n");
            // Show the content (assuming ASCII/UTF-8 compatible)
            if let Ok(text) = core::str::from_utf8(&data) {
                msg.push_str(text);
            } else {
                msg.push_str("(binary data)");
            }
            message_box("File Read OK", &msg);
        }
        None => {
            let err = last_error();
            let mut msg = String::from("Failed to read file!\nError code: ");
            msg.push_str(&fmt::u32_to_str(err));
            message_box("Error", &msg);
            return 1;
        }
    }

    // Clean up - delete test file
    let wide_path = fmt::to_wide_null(test_path);
    unsafe { DeleteFileW(wide_path.as_ptr()) };

    message_box("Done", "File I/O test completed successfully!");
    0
}
