//! # Hello Windows CE — Minimal Example
//!
//! Displays a MessageBox on a Windows CE 6.0 device.
//!
//! ## Build
//! ```powershell
//! cargo +nightly build --example hello_ce --release
//! ```
//!
//! ## Deploy
//! Copy the resulting `.exe` from `target/armv4t-unknown-wince/release/examples/`
//! to your Windows CE device and run it.

#![no_std]
#![no_main]

extern crate alloc;
extern crate wince6;

use wince6::ce_api;
use wince6::fmt;

/// Application entry point — called by WinMain.
#[no_mangle]
pub fn ce_main() -> i32 {
    // Display a simple Hello World message box
    ce_api::message_box("Rust on WinCE", "Hello from Rust on Windows CE 6.0! 🦀");

    // Show some system info
    let ticks = ce_api::tick_count();
    let mut info = alloc::string::String::from("System uptime: ");
    info.push_str(&fmt::u32_to_str(ticks / 1000));
    info.push_str(" seconds\n\nTick count: ");
    info.push_str(&fmt::u32_to_str(ticks));
    info.push_str(" ms");

    ce_api::message_box("System Info", &info);

    // Ask user if they want to exit
    if ce_api::message_box_yesno("Exit", "Do you want to exit?") {
        0 // Exit code 0 = success
    } else {
        // Wait 2 seconds then exit anyway
        ce_api::sleep_ms(2000);
        0
    }
}
