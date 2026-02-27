//! # Windows CE 6.0 API FFI Bindings
//!
//! Safe and unsafe bindings to `coredll.dll` — the core system library of Windows CE.
//! This is the CE equivalent of `kernel32.dll` + `user32.dll` on desktop Windows.

#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(dead_code)]

// =============================================================================
// Fundamental Type Definitions
// =============================================================================

/// Windows BOOL type (4 bytes, 0 = FALSE, non-zero = TRUE)
pub type BOOL = i32;
/// Unsigned 8-bit
pub type BYTE = u8;
/// Unsigned 16-bit
pub type WORD = u16;
/// Unsigned 32-bit
pub type DWORD = u32;
/// Unsigned pointer-sized integer
pub type UINT = u32;
/// Signed 32-bit
pub type INT = i32;
/// Signed 32-bit long
pub type LONG = i32;
/// Unsigned 32-bit long
pub type ULONG = u32;
/// Pointer-sized unsigned integer
pub type UINT_PTR = usize;
/// Pointer-sized signed integer
pub type INT_PTR = isize;
/// Long pointer-sized
pub type LONG_PTR = isize;
/// Handle type
pub type HANDLE = *mut core::ffi::c_void;
/// Window handle
pub type HWND = HANDLE;
/// Module/Instance handle
pub type HINSTANCE = HANDLE;
/// Wide character (UTF-16)
pub type WCHAR = u16;
/// Long pointer to wide string
pub type LPCWSTR = *const WCHAR;
/// Long pointer to mutable wide string
pub type LPWSTR = *mut WCHAR;
/// Long pointer to void
pub type LPVOID = *mut core::ffi::c_void;
/// Long pointer to const void
pub type LPCVOID = *const core::ffi::c_void;
/// Size type
pub type SIZE_T = usize;

// =============================================================================
// Constants
// =============================================================================

// --- Boolean ---
pub const TRUE: BOOL = 1;
pub const FALSE: BOOL = 0;

// --- Invalid Handle ---
pub const INVALID_HANDLE_VALUE: HANDLE = -1isize as HANDLE;

// --- NULL ---
pub const NULL: *mut core::ffi::c_void = core::ptr::null_mut();
pub const NULL_HWND: HWND = core::ptr::null_mut();

// --- MessageBox Flags ---
pub const MB_OK: UINT = 0x0000_0000;
pub const MB_OKCANCEL: UINT = 0x0000_0001;
pub const MB_ABORTRETRYIGNORE: UINT = 0x0000_0002;
pub const MB_YESNOCANCEL: UINT = 0x0000_0003;
pub const MB_YESNO: UINT = 0x0000_0004;
pub const MB_RETRYCANCEL: UINT = 0x0000_0005;
pub const MB_ICONHAND: UINT = 0x0000_0010;
pub const MB_ICONQUESTION: UINT = 0x0000_0020;
pub const MB_ICONEXCLAMATION: UINT = 0x0000_0030;
pub const MB_ICONASTERISK: UINT = 0x0000_0040;
pub const MB_ICONERROR: UINT = MB_ICONHAND;
pub const MB_ICONWARNING: UINT = MB_ICONEXCLAMATION;
pub const MB_ICONINFORMATION: UINT = MB_ICONASTERISK;

// --- MessageBox Return Values ---
pub const IDOK: INT = 1;
pub const IDCANCEL: INT = 2;
pub const IDABORT: INT = 3;
pub const IDRETRY: INT = 4;
pub const IDIGNORE: INT = 5;
pub const IDYES: INT = 6;
pub const IDNO: INT = 7;

// --- File Access Flags ---
pub const GENERIC_READ: DWORD = 0x8000_0000;
pub const GENERIC_WRITE: DWORD = 0x4000_0000;
pub const GENERIC_EXECUTE: DWORD = 0x2000_0000;
pub const GENERIC_ALL: DWORD = 0x1000_0000;

// --- File Share Flags ---
pub const FILE_SHARE_READ: DWORD = 0x0000_0001;
pub const FILE_SHARE_WRITE: DWORD = 0x0000_0002;

// --- File Creation Disposition ---
pub const CREATE_NEW: DWORD = 1;
pub const CREATE_ALWAYS: DWORD = 2;
pub const OPEN_EXISTING: DWORD = 3;
pub const OPEN_ALWAYS: DWORD = 4;
pub const TRUNCATE_EXISTING: DWORD = 5;

// --- File Attributes ---
pub const FILE_ATTRIBUTE_NORMAL: DWORD = 0x0000_0080;
pub const FILE_ATTRIBUTE_READONLY: DWORD = 0x0000_0001;
pub const FILE_ATTRIBUTE_HIDDEN: DWORD = 0x0000_0002;
pub const FILE_ATTRIBUTE_DIRECTORY: DWORD = 0x0000_0010;

// --- Virtual Memory Allocation ---
pub const MEM_COMMIT: DWORD = 0x0000_1000;
pub const MEM_RESERVE: DWORD = 0x0000_2000;
pub const MEM_RELEASE: DWORD = 0x0000_8000;
pub const MEM_DECOMMIT: DWORD = 0x0000_4000;

pub const PAGE_NOACCESS: DWORD = 0x01;
pub const PAGE_READONLY: DWORD = 0x02;
pub const PAGE_READWRITE: DWORD = 0x04;
pub const PAGE_EXECUTE: DWORD = 0x10;
pub const PAGE_EXECUTE_READ: DWORD = 0x20;
pub const PAGE_EXECUTE_READWRITE: DWORD = 0x40;

// --- Process ---
pub const INFINITE: DWORD = 0xFFFF_FFFF;

// =============================================================================
// Structures
// =============================================================================

/// SECURITY_ATTRIBUTES (simplified for CE)
#[repr(C)]
pub struct SECURITY_ATTRIBUTES {
    pub nLength: DWORD,
    pub lpSecurityDescriptor: LPVOID,
    pub bInheritHandle: BOOL,
}

/// OVERLAPPED structure for async I/O
#[repr(C)]
pub struct OVERLAPPED {
    pub Internal: UINT_PTR,
    pub InternalHigh: UINT_PTR,
    pub Offset: DWORD,
    pub OffsetHigh: DWORD,
    pub hEvent: HANDLE,
}

/// SYSTEMTIME structure
#[repr(C)]
pub struct SYSTEMTIME {
    pub wYear: WORD,
    pub wMonth: WORD,
    pub wDayOfWeek: WORD,
    pub wDay: WORD,
    pub wHour: WORD,
    pub wMinute: WORD,
    pub wSecond: WORD,
    pub wMilliseconds: WORD,
}

/// WIN32_FIND_DATAW for file enumeration
#[repr(C)]
pub struct WIN32_FIND_DATAW {
    pub dwFileAttributes: DWORD,
    pub ftCreationTime: FILETIME,
    pub ftLastAccessTime: FILETIME,
    pub ftLastWriteTime: FILETIME,
    pub nFileSizeHigh: DWORD,
    pub nFileSizeLow: DWORD,
    pub dwOID: DWORD,
    pub cFileName: [WCHAR; 260],
}

/// FILETIME
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FILETIME {
    pub dwLowDateTime: DWORD,
    pub dwHighDateTime: DWORD,
}

// =============================================================================
// Foreign Function Interface — coredll.dll
// =============================================================================

extern "system" {
    // -------------------------------------------------------------------------
    // Message Box
    // -------------------------------------------------------------------------

    /// Display a message box dialog.
    ///
    /// # Parameters
    /// - `hWnd`      — Owner window handle (use NULL_HWND for no owner)
    /// - `lpText`    — Message text (wide string)
    /// - `lpCaption` — Title text (wide string)
    /// - `uType`     — Button/icon flags (e.g. MB_OK | MB_ICONINFORMATION)
    pub fn MessageBoxW(
        hWnd: HWND,
        lpText: LPCWSTR,
        lpCaption: LPCWSTR,
        uType: UINT,
    ) -> INT;

    // -------------------------------------------------------------------------
    // File I/O
    // -------------------------------------------------------------------------

    /// Create or open a file.
    pub fn CreateFileW(
        lpFileName: LPCWSTR,
        dwDesiredAccess: DWORD,
        dwShareMode: DWORD,
        lpSecurityAttributes: *mut SECURITY_ATTRIBUTES,
        dwCreationDisposition: DWORD,
        dwFlagsAndAttributes: DWORD,
        hTemplateFile: HANDLE,
    ) -> HANDLE;

    /// Read data from a file.
    pub fn ReadFile(
        hFile: HANDLE,
        lpBuffer: LPVOID,
        nNumberOfBytesToRead: DWORD,
        lpNumberOfBytesRead: *mut DWORD,
        lpOverlapped: *mut OVERLAPPED,
    ) -> BOOL;

    /// Write data to a file.
    pub fn WriteFile(
        hFile: HANDLE,
        lpBuffer: LPCVOID,
        nNumberOfBytesToWrite: DWORD,
        lpNumberOfBytesWritten: *mut DWORD,
        lpOverlapped: *mut OVERLAPPED,
    ) -> BOOL;

    /// Close an open handle.
    pub fn CloseHandle(hObject: HANDLE) -> BOOL;

    /// Delete a file.
    pub fn DeleteFileW(lpFileName: LPCWSTR) -> BOOL;

    /// Move/rename a file.
    pub fn MoveFileW(
        lpExistingFileName: LPCWSTR,
        lpNewFileName: LPCWSTR,
    ) -> BOOL;

    /// Create a directory.
    pub fn CreateDirectoryW(
        lpPathName: LPCWSTR,
        lpSecurityAttributes: *mut SECURITY_ATTRIBUTES,
    ) -> BOOL;

    /// Remove a directory.
    pub fn RemoveDirectoryW(lpPathName: LPCWSTR) -> BOOL;

    /// Find first file matching a pattern.
    pub fn FindFirstFileW(
        lpFileName: LPCWSTR,
        lpFindFileData: *mut WIN32_FIND_DATAW,
    ) -> HANDLE;

    /// Find next file in a search.
    pub fn FindNextFileW(
        hFindFile: HANDLE,
        lpFindFileData: *mut WIN32_FIND_DATAW,
    ) -> BOOL;

    /// Close a find handle.
    pub fn FindClose(hFindFile: HANDLE) -> BOOL;

    /// Get file size.
    pub fn GetFileSize(
        hFile: HANDLE,
        lpFileSizeHigh: *mut DWORD,
    ) -> DWORD;

    // -------------------------------------------------------------------------
    // Memory Management
    // -------------------------------------------------------------------------

    /// Allocate virtual memory.
    pub fn VirtualAlloc(
        lpAddress: LPVOID,
        dwSize: SIZE_T,
        flAllocationType: DWORD,
        flProtect: DWORD,
    ) -> LPVOID;

    /// Free virtual memory.
    pub fn VirtualFree(
        lpAddress: LPVOID,
        dwSize: SIZE_T,
        dwFreeType: DWORD,
    ) -> BOOL;

    /// Heap-based memory allocation.
    pub fn LocalAlloc(uFlags: UINT, uBytes: SIZE_T) -> HANDLE;

    /// Free heap memory.
    pub fn LocalFree(hMem: HANDLE) -> HANDLE;

    // -------------------------------------------------------------------------
    // System Information & Time
    // -------------------------------------------------------------------------

    /// Get tick count in milliseconds since system boot.
    pub fn GetTickCount() -> DWORD;

    /// Get local system time.
    pub fn GetLocalTime(lpSystemTime: *mut SYSTEMTIME);

    /// Get system time (UTC).
    pub fn GetSystemTime(lpSystemTime: *mut SYSTEMTIME);

    // -------------------------------------------------------------------------
    // Process & Thread
    // -------------------------------------------------------------------------

    /// Sleep for specified milliseconds.
    pub fn Sleep(dwMilliseconds: DWORD);

    /// Get the last error code.
    pub fn GetLastError() -> DWORD;

    /// Set the last error code.
    pub fn SetLastError(dwErrCode: DWORD);

    /// Exit the current process.
    pub fn ExitProcess(uExitCode: UINT) -> !;

    /// Get current thread ID.
    pub fn GetCurrentThreadId() -> DWORD;

    /// Get current process ID.
    pub fn GetCurrentProcessId() -> DWORD;

    // -------------------------------------------------------------------------
    // String Operations
    // -------------------------------------------------------------------------

    /// Get length of a wide string.
    pub fn lstrlenW(lpString: LPCWSTR) -> INT;

    // -------------------------------------------------------------------------
    // Debug
    // -------------------------------------------------------------------------

    /// Output a debug string (visible in CE debug console).
    pub fn OutputDebugStringW(lpOutputString: LPCWSTR);
}

// =============================================================================
// Safe Wrapper Functions
// =============================================================================

/// Show a message box with the given title and text.
///
/// # Example
/// ```no_run
/// message_box("My App", "Hello from Rust on Windows CE!");
/// ```
pub fn message_box(title: &str, text: &str) {
    let title_wide = crate::fmt::to_wide_null(title);
    let text_wide = crate::fmt::to_wide_null(text);
    unsafe {
        MessageBoxW(
            NULL_HWND,
            text_wide.as_ptr(),
            title_wide.as_ptr(),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}

/// Show a Yes/No message box. Returns `true` if user clicked Yes.
pub fn message_box_yesno(title: &str, text: &str) -> bool {
    let title_wide = crate::fmt::to_wide_null(title);
    let text_wide = crate::fmt::to_wide_null(text);
    let result = unsafe {
        MessageBoxW(
            NULL_HWND,
            text_wide.as_ptr(),
            title_wide.as_ptr(),
            MB_YESNO | MB_ICONQUESTION,
        )
    };
    result == IDYES
}

/// Get the number of milliseconds since the system was started.
pub fn tick_count() -> u32 {
    unsafe { GetTickCount() }
}

/// Sleep for the specified number of milliseconds.
pub fn sleep_ms(ms: u32) {
    unsafe { Sleep(ms) }
}

/// Get the last Win32 error code.
pub fn last_error() -> u32 {
    unsafe { GetLastError() }
}

/// Output a debug string to the CE debug console.
pub fn debug_print(msg: &str) {
    let wide = crate::fmt::to_wide_null(msg);
    unsafe { OutputDebugStringW(wide.as_ptr()) }
}

/// Exit the process with the given exit code.
pub fn exit(code: u32) -> ! {
    unsafe { ExitProcess(code) }
}
