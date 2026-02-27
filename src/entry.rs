//! # Windows CE Entry Point
//!
//! Provides the entry point for Windows CE applications.
//! Windows CE uses `WinMain` (or `wWinMain`) as the application entry point,
//! similar to desktop Windows but with some CE-specific differences.

#![allow(non_snake_case)]

use crate::ce_api::{HINSTANCE, LPWSTR, INT};

// =============================================================================
// User-Defined Main
// =============================================================================

// Users implement this function as their application entry point.
// It is called by our WinMain after CRT initialization.
extern "Rust" {
    fn ce_main() -> i32;
}

// =============================================================================
// WinMain Entry Point
// =============================================================================

/// The actual Windows CE entry point.
/// CeGCC and MSVC both expect this symbol for CE executables.
///
/// This function:
/// 1. Performs minimal initialization
/// 2. Calls the user-defined `ce_main()` function
/// 3. Exits with the returned code
#[no_mangle]
pub unsafe extern "system" fn WinMainCRTStartup() {
    // Call user's main function
    let exit_code = ce_main();
    crate::ce_api::ExitProcess(exit_code as u32);
}

/// Alternative wWinMain entry point for compatibility.
#[no_mangle]
pub unsafe extern "system" fn wWinMain(
    _hInstance: HINSTANCE,
    _hPrevInstance: HINSTANCE,
    _lpCmdLine: LPWSTR,
    _nCmdShow: INT,
) -> INT {
    ce_main()
}

/// Standard WinMain entry point.
#[no_mangle]
pub unsafe extern "system" fn WinMain(
    _hInstance: HINSTANCE,
    _hPrevInstance: HINSTANCE,
    _lpCmdLine: LPWSTR,
    _nCmdShow: INT,
) -> INT {
    ce_main()
}

// =============================================================================
// CRT Initialization Stubs
// =============================================================================

// These symbols may be required by the linker for CRT initialization.
// On CE, we provide minimal stubs.

/// C runtime initialization (stub)
#[no_mangle]
pub unsafe extern "C" fn __security_init_cookie() {}

/// C runtime buffer overflow handler (stub)
#[no_mangle]
pub unsafe extern "C" fn __report_gsfailure() -> ! {
    crate::ce_api::ExitProcess(1);
}
