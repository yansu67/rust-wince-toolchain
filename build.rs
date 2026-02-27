//! Build script for rust-wince6
//!
//! Handles the creation of a stub library for coredll.dll so the linker
//! can resolve symbols during cross-compilation. On the actual Windows CE
//! device, these symbols are resolved from coredll.dll at runtime.

use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;

fn main() {
    let out_dir = env::var("OUT_DIR").unwrap();
    let target = env::var("TARGET").unwrap_or_default();

    // Only create stub library for WinCE targets
    if target.contains("wince") || target.contains("armv4t") || target.contains("arm") {
        // Create an empty stub archive for coredll
        // The actual coredll.dll is loaded at runtime on the CE device
        let stub_dir = Path::new(&out_dir).join("stubs");
        fs::create_dir_all(&stub_dir).ok();

        // Create minimal stub object to make an archive
        let stub_path = stub_dir.join("coredll_stub.o");

        // Try to create empty stub with llvm-ar or just create empty file
        // The linker just needs to find _something_ named libcoredll.a
        let ar_path = find_llvm_ar();
        if let Some(ar) = ar_path {
            // Create empty archive
            let lib_path = stub_dir.join("libcoredll.a");
            let _ = Command::new(&ar)
                .args(["rcs", lib_path.to_str().unwrap()])
                .output();
        } else {
            // Fallback: create an empty file as stub
            let lib_path = stub_dir.join("libcoredll.a");
            fs::write(&lib_path, b"!<arch>\n").ok();
        }

        println!("cargo:rustc-link-search=native={}", stub_dir.display());
        println!("cargo:rustc-link-lib=static=coredll");
    }

    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=targets/");
}

fn find_llvm_ar() -> Option<String> {
    // Try to find llvm-ar from the Rust toolchain
    if let Ok(home) = env::var("RUSTUP_HOME") {
        let paths = [
            format!("{home}/toolchains/nightly-x86_64-pc-windows-msvc/lib/rustlib/x86_64-pc-windows-msvc/bin/llvm-ar.exe"),
            format!("{home}/toolchains/stable-x86_64-pc-windows-msvc/lib/rustlib/x86_64-pc-windows-msvc/bin/llvm-ar.exe"),
        ];
        for p in &paths {
            if Path::new(p).exists() {
                return Some(p.clone());
            }
        }
    }

    // Try PATH
    if Command::new("llvm-ar").arg("--version").output().is_ok() {
        return Some("llvm-ar".to_string());
    }

    None
}
