//! # rust-wince6 — Rust Cross-Compilation Library for Windows CE 6.0
//!
//! This crate provides the foundation for building Rust applications
//! that target Windows CE 6.0 devices. It includes:
//!
//! - **FFI bindings** to `coredll.dll` (the CE system library)
//! - **Entry point** handling (`WinMain` / `WinMainCRTStartup`)
//! - **Formatting utilities** for `no_std` environments
//!
//! ## Architecture Support
//!
//! | Target                        | Architecture | JSON Spec                          |
//! |-------------------------------|--------------|-------------------------------------|
//! | `armv4t-unknown-wince`        | ARMv4T       | `targets/armv4t-unknown-wince.json` |
//! | `i586-unknown-wince`          | x86 (i586)   | `targets/i586-unknown-wince.json`   |
//!
//! ## Quick Start
//!
//! ```rust,ignore
//! #![no_std]
//! #![no_main]
//!
//! extern crate alloc;
//! extern crate wince6;
//!
//! use wince6::ce_api;
//!
//! #[no_mangle]
//! pub fn ce_main() -> i32 {
//!     ce_api::message_box("Rust CE", "Hello from Rust on Windows CE 6!");
//!     0
//! }
//! ```

#![no_std]

extern crate alloc;

// =============================================================================
// Modules
// =============================================================================

/// Windows CE API FFI bindings to `coredll.dll`
pub mod ce_api;

/// Windows CE entry point handlers
pub mod entry;

/// String formatting and conversion utilities for `no_std`
pub mod fmt;

// =============================================================================
// Panic Handler
// =============================================================================

/// Panic handler for `no_std` — shows a message box with the panic info,
/// then exits the process.
#[cfg(not(test))]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    // Try to display the panic message via MessageBox
    // Fall back to just showing "PANIC" if formatting fails
    let title = fmt::to_wide_null("RUST PANIC");

    // Build a minimal panic message
    let msg = if let Some(location) = info.location() {
        let mut s = alloc::string::String::from("Panic at ");
        s.push_str(location.file());
        s.push(':');
        s.push_str(&fmt::u32_to_str(location.line()));
        s
    } else {
        alloc::string::String::from("Panic occurred (no location info)")
    };

    let msg_wide = fmt::to_wide_null(&msg);

    unsafe {
        ce_api::MessageBoxW(
            ce_api::NULL_HWND,
            msg_wide.as_ptr(),
            title.as_ptr(),
            ce_api::MB_OK | ce_api::MB_ICONERROR,
        );
        ce_api::ExitProcess(1);
    }
}

// =============================================================================
// Global Allocator
// =============================================================================

/// Minimal global allocator using Windows CE LocalAlloc/LocalFree.
/// Required for `alloc` crate support (Vec, String, etc.).
mod allocator {
    use core::alloc::{GlobalAlloc, Layout};
    use crate::ce_api;

    struct CeAllocator;

    unsafe impl GlobalAlloc for CeAllocator {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            // LMEM_FIXED = 0x0000, LMEM_ZEROINIT = 0x0040
            let ptr = ce_api::LocalAlloc(0x0040, layout.size());
            ptr as *mut u8
        }

        unsafe fn dealloc(&self, ptr: *mut u8, _layout: Layout) {
            ce_api::LocalFree(ptr as ce_api::HANDLE);
        }
    }

    #[global_allocator]
    static ALLOCATOR: CeAllocator = CeAllocator;
}

// =============================================================================
// Re-exports for convenience
// =============================================================================

pub use ce_api::{
    message_box, message_box_yesno, tick_count, sleep_ms,
    last_error, debug_print, exit,
};
