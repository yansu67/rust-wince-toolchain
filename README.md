# 🦀 rust-wince6 — Rust Cross-Compiler untuk Windows CE 6.0

Toolchain cross-compilation Rust untuk membuat aplikasi **Windows CE 6.0** menggunakan bahasa Rust.  
**Tidak memerlukan CeGCC** — menggunakan `rust-lld` yang sudah termasuk di Rust nightly.

> ⚠️ **Eksperimental** — Windows CE tidak didukung resmi oleh Rust. Menggunakan custom target specification dan `no_std`.

## ✨ Fitur

- 📦 Custom target spec **ARMv4T** dan **x86 (i586)** untuk Windows CE 6
- 🔗 FFI bindings ke `coredll.dll` (system library utama di Windows CE)
- 🖥️ MessageBox, File I/O, Memory Management, Timing APIs
- 💥 Panic handler → MessageBox error dialog
- 🧠 Global allocator via `LocalAlloc`/`LocalFree`
- 🔄 Build pipeline otomatis: Rust → ELF → PE executable
- ❌ **Tidak perlu CeGCC** — pakai `rust-lld` bawaan Rust

## 📁 Struktur Proyek

```
rust-wince6/
├── .cargo/config.toml          # Target default + build-std config
├── targets/
│   ├── armv4t-unknown-wince.json   # Target ARM CE 6 (rust-lld)
│   └── i586-unknown-wince.json     # Target x86 CE 6
├── src/
│   ├── lib.rs                # no_std lib, panic handler, allocator
│   ├── ce_api.rs             # FFI bindings ke coredll.dll
│   ├── entry.rs              # WinMain entry point
│   └── fmt.rs                # UTF-8 → UTF-16 conversion
├── examples/
│   ├── hello_ce.rs           # Hello World MessageBox
│   └── file_io.rs            # File read/write
├── scripts/
│   ├── build.ps1             # Build + convert otomatis
│   ├── elf2pe.ps1            # ELF → PE converter
│   └── setup.ps1             # Setup environment
├── build.rs                  # Stub libcoredll.a creator
├── Cargo.toml
└── README.md
```

## 🔧 Prasyarat

### Rust Nightly + rust-src

```powershell
rustup install nightly
rustup component add rust-src --toolchain nightly
```

> ✅ Hanya ini yang diperlukan! Tidak perlu install CeGCC atau SDK lain.

## 🚀 Cara Build

### One-Click Build (Rekomendasi)

```powershell
# Build example hello_ce
.\scripts\build.ps1 -Example hello_ce

# Build example file_io
.\scripts\build.ps1 -Example file_io

# Build untuk x86 CE (emulator)
.\scripts\build.ps1 -Example hello_ce -Target x86
```

### Manual Build (2 langkah)

```powershell
# Langkah 1: Compile Rust → ELF
cargo +nightly build -Zjson-target-spec --example hello_ce --release

# Langkah 2: Convert ELF → PE untuk Windows CE
.\scripts\elf2pe.ps1 -InputFile target\armv4t-unknown-wince\release\examples\hello_ce.exe
```

Output: `hello_ce_ce.exe` (PE executable, siap deploy ke device CE)

### Build Pipeline

```
Rust Source → rustc (ARM) → Object Files → rust-lld → ELF Binary → elf2pe.ps1 → PE .exe
```

## 📱 Deploy ke Device

1. **Connect** — Hubungkan device CE via ActiveSync / Windows Mobile Device Center
2. **Copy** — Salin file `*_ce.exe` ke device
3. **Run** — Jalankan di device

## 📖 Membuat Aplikasi Baru

### Minimal Example

```rust
#![no_std]
#![no_main]

extern crate alloc;
extern crate wince6;

use wince6::ce_api;

#[no_mangle]
pub fn ce_main() -> i32 {
    ce_api::message_box("App Saya", "Hello dari Rust di Windows CE 6!");
    0
}
```

### File I/O

```rust
use wince6::ce_api::*;
use wince6::fmt;

fn write_log(text: &str) {
    let path = fmt::to_wide_null("\\Temp\\log.txt");
    let handle = unsafe {
        CreateFileW(path.as_ptr(), GENERIC_WRITE, 0,
            core::ptr::null_mut(), CREATE_ALWAYS,
            FILE_ATTRIBUTE_NORMAL, NULL)
    };
    if handle != INVALID_HANDLE_VALUE {
        let data = text.as_bytes();
        let mut written: DWORD = 0;
        unsafe {
            WriteFile(handle, data.as_ptr() as _, data.len() as _, &mut written, core::ptr::null_mut());
            CloseHandle(handle);
        }
    }
}
```

## 🔍 API Tersedia

### Safe Wrappers

| Fungsi | Deskripsi |
|--------|-----------|
| `message_box(title, text)` | MessageBox OK |
| `message_box_yesno(title, text)` | MessageBox Yes/No → bool |
| `tick_count()` | Uptime dalam ms |
| `sleep_ms(ms)` | Sleep |
| `debug_print(msg)` | Debug output |
| `exit(code)` | Exit process |

### Raw FFI (coredll.dll)

MessageBoxW, CreateFileW, ReadFile, WriteFile, CloseHandle, DeleteFileW, MoveFileW, CreateDirectoryW, VirtualAlloc, VirtualFree, GetTickCount, Sleep, GetLastError, ExitProcess, OutputDebugStringW, dan lainnya.

## ❓ Troubleshooting

| Error | Solusi |
|-------|--------|
| nightly not installed | `rustup install nightly` |
| can't find crate for core | `rustup component add rust-src --toolchain nightly` |
| `.json` target specs require... | Tambah `-Zjson-target-spec` ke command |
| Execution policy | `Set-ExecutionPolicy -Scope CurrentUser RemoteSigned` |

## ⚠️ Batasan

- Binary **hanya berjalan di Windows CE 6** (tidak di Windows desktop)
- `coredll.dll` symbols di-resolve saat runtime di device CE
- Belum support dynamic linking ke DLL lain
- Belum ada `std` library — hanya `core` + `alloc`

## 📄 Lisensi

MIT License
