//! C FFI example demonstrating C-compatible types, `extern "C"` functions, and bit preservation.

#![allow(unused_unsafe)] // We use unsafe to demonstrate real FFI patterns

use neobit::neobit;

// C-compatible type definitions
type CInt = i32;

#[cfg(unix)]
type ModeT = u32;

// Common open flags (POSIX values)
const O_RDONLY: CInt = 0;
const O_WRONLY: CInt = 1;
const O_RDWR: CInt = 2;
const O_CREAT: CInt = 0o100;
const O_TRUNC: CInt = 0o1000;
const O_APPEND: CInt = 0o2000;

#[cfg(unix)]
mod mode_constants {
    use super::ModeT;
    pub const S_IRUSR: ModeT = 0o400;
    pub const S_IWUSR: ModeT = 0o200;
    pub const S_IXUSR: ModeT = 0o100;
    pub const S_IRGRP: ModeT = 0o040;
    pub const S_IWGRP: ModeT = 0o020;
    pub const S_IXGRP: ModeT = 0o010;
    pub const S_IROTH: ModeT = 0o004;
    pub const S_IWOTH: ModeT = 0o002;
    pub const S_IXOTH: ModeT = 0o001;
}

neobit! {
    /// File open flags compatible with C (`i32`).
    #[repr(transparent)]
    pub struct OpenFlags: CInt {
        const RDONLY   = O_RDONLY;
        const WRONLY   = O_WRONLY;
        const RDWR     = O_RDWR;
        const CREAT    = O_CREAT;
        const TRUNC    = O_TRUNC;
        const APPEND   = O_APPEND;
    }
}

#[cfg(unix)]
neobit! {
    /// File permission flags compatible with C (Unix only).
    #[repr(transparent)]
    pub struct FileMode: ModeT {
        const RUSR = mode_constants::S_IRUSR;
        const WUSR = mode_constants::S_IWUSR;
        const XUSR = mode_constants::S_IXUSR;
        const RGRP = mode_constants::S_IRGRP;
        const WGRP = mode_constants::S_IWGRP;
        const XGRP = mode_constants::S_IXGRP;
        const ROTH = mode_constants::S_IROTH;
        const WOTH = mode_constants::S_IWOTH;
        const XOTH = mode_constants::S_IXOTH;
    }
}

neobit! {
    /// Hardware register flags (matches C definition)
    #[repr(transparent)]
    pub struct RegisterFlags: u32 {
        const READY    = 0x01;
        const ERROR    = 0x02;
        const BUSY     = 0x04;
        const DATA_RDY = 0x08;
    }
}

// Mock C functions for demonstration
#[no_mangle]
pub extern "C" fn read_register() -> u32 {
    RegisterFlags::READY.bits() | RegisterFlags::DATA_RDY.bits()
}

#[no_mangle]
pub extern "C" fn write_register(value: u32) {
    println!("Wrote register value: {:#010x}", value);
}

fn read_status() -> RegisterFlags {
    let raw = unsafe { read_register() };
    RegisterFlags::from_bits_retain(raw) // Preserves ALL bits including unknown ones
}

fn set_ready_flag() {
    let updated = read_status() | RegisterFlags::READY;
    unsafe { write_register(updated.bits()) };
}

fn clear_error_flag() {
    let updated = read_status() - RegisterFlags::ERROR;
    unsafe { write_register(updated.bits()) };
}

fn main() {
    // 1. Signed CInt open() flags
    let mut flags = OpenFlags::WRONLY | OpenFlags::CREAT | OpenFlags::TRUNC;
    println!("Open flags: {:?} ({:#x})", flags, flags.bits());
    println!("Contains CREAT? {}", flags.contains(OpenFlags::CREAT));

    flags.insert(OpenFlags::APPEND);
    flags.remove(OpenFlags::TRUNC);
    println!("Modified open flags: {:?}", flags);

    #[cfg(unix)]
    {
        let mode = FileMode::RUSR | FileMode::WUSR | FileMode::RGRP | FileMode::ROTH;
        println!("File mode: {:?} ({:#o})", mode, mode.bits());
        println!("Contains WUSR? {}", mode.contains(FileMode::WUSR));
    }

    // 2. extern "C" register access & unknown bit preservation
    let status = read_status();
    println!("\nRegister status: {:?} ({:#010x})", status, status.bits());

    set_ready_flag();
    clear_error_flag();

    let raw_with_unknown = 0x1234;
    let retained = RegisterFlags::from_bits_retain(raw_with_unknown);
    println!(
        "Retained unknown bits: {:?} (unknown={:#010x})",
        retained,
        (retained - RegisterFlags::all()).bits()
    );

    println!("\nAll examples passed!");
}
