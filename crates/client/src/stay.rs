//! Keeps this library in memory until the program ends.
//!
//! Godot unloads it a moment before that. Lilypad's threads may still be busy then, for seconds if its server has stopped
//! answering, and would run on in code that is gone. Waiting for them would make quitting slow, and the end of the program
//! ends them anyway.
use std::ffi::c_void;

/// False if the system would not have it.
#[cfg(unix)]
pub fn loaded() -> bool {
    let here = loaded as fn() -> bool as *const c_void;
    // SAFETY: `dladdr` fills `info` in or returns 0, and its path belongs to this library, which is loaded: it is only looked up again.
    unsafe {
        let mut info: libc::Dl_info = std::mem::zeroed();
        libc::dladdr(here, &mut info) != 0 && !libc::dlopen(info.dli_fname, libc::RTLD_NOW | libc::RTLD_NOLOAD | libc::RTLD_NODELETE).is_null()
    }
}
/// False if the system would not have it.
#[cfg(windows)]
pub fn loaded() -> bool {
    #[link(name = "kernel32")]
    unsafe extern "system" { fn GetModuleHandleExW(flags: u32, name: *const c_void, module: *mut *mut c_void) -> i32; }
    const PIN: u32 = 1;
    const FROM_ADDRESS: u32 = 4;
    let mut module = std::ptr::null_mut();
    // SAFETY: with FROM_ADDRESS the "name" is any address inside the library.
    unsafe { GetModuleHandleExW(PIN | FROM_ADDRESS, loaded as fn() -> bool as *const c_void, &mut module) != 0 }
}
