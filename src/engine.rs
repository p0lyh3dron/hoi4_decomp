//! Engine-level subsystem initialisation.
//!
//! These functions are called by the game main (`FUN_007c9b90`) during
//! startup. Reversed functions are implemented; unreversed ones are
//! declared with `todo!()` bodies naming their address.

use std::time::Instant;

// --- Reversed: FUN_007df5c0 (0x007df5c0) ---
// Original signature: `void FUN_007df5c0(void)`
// Called by: FUN_007c9b90 (0x007c9b90) step 1.
// Calls: std::chrono::_V2::steady_clock::now() (stores into _DAT_0464ca08)
/// Global: `_DAT_0464ca08` — startup timestamp (steady_clock)
pub static mut DAT_0464ca08: Option<Instant> = None;

/// Engine subsystem init (step 1): records the startup timestamp.
pub fn fun_007df5c0() {
    unsafe {
        DAT_0464ca08 = Some(Instant::now());
    }
}

// --- Reversed: FUN_0371b720 (0x0371b720) ---
// Original signature: `void FUN_0371b720(undefined8 param_1)`
// Called by: FUN_007c9b90 (0x007c9b90) step 2, with FUN_007c8e50.
// Body: `DAT_04917e20 = param_1;` — stores the init callback pointer.
/// Global: `DAT_04917e20` — registered init callback
pub static mut DAT_04917e20: Option<fn(i32, &mut u8, &mut u8) -> u64> = None;

/// Register init callback: stores `callback` into DAT_04917e20.
pub fn fun_0371b720(callback: fn(i32, &mut u8, &mut u8) -> u64) {
    unsafe {
        DAT_04917e20 = Some(callback);
    }
}

// --- Reversed: FUN_007c8e50 (0x007c8e50) ---
// Original signature: `ulong FUN_007c8e50(void)` (uses in_ECX, in_R8, in_R9)
// Called via: registered as init callback by FUN_0371b720.
// Calls: FUN_03727d10 (error/abort, does not return) in failure paths.
/// Globals checked: DAT_0464c840, DAT_0464c891, DAT_0464c958, DAT_0461d11b
pub static mut DAT_0464c840: bool = false;
pub static mut DAT_0464c891: bool = false;
pub static mut DAT_0464c958: u8 = 0;
pub static mut DAT_0461d11b: bool = false;

/// Init callback. `ecx` selects the branch (0 = first-time init, else = re-init).
/// Writes results to the `r8` (success flag) and `r9` (status) output pointers.
/// Returns 0 on success path, or terminates on failure.
pub fn fun_007c8e50(ecx: i32, r8: &mut u8, r9: &mut u8) -> u64 {
    if ecx == 0 {
        if unsafe { DAT_0464c840 } {
            // FUN_03727d10(...) — does not return
            panic!("FUN_03727d10 abort (DAT_0464c840 set)");
        }
        if unsafe { DAT_0464c891 } {
            panic!("FUN_03727d10 abort (DAT_0464c891 set)");
        }
        *r9 = 1;
        *r8 = 0;
        u64::from(unsafe { DAT_0464c840 } == false) as u64
    } else {
        if unsafe { DAT_0464c958 } == 1 {
            // std::terminate()
            panic!("std::terminate (DAT_0464c958 == 1)");
        }
        if unsafe { DAT_0464c840 } || unsafe { DAT_0461d11b } {
            panic!("FUN_03727d10 abort (DAT_0464c840 or DAT_0461d11b set)");
        }
        0
    }
}

// --- Reversed: FUN_0376c610 (0x0376c610) ---
// Original signature: `void FUN_0376c610(void)`
// Called by: FUN_007c9b90 (0x007c9b90) step 3.
// Sets DAT_0491a421 = 1, initialises thread-local "Main Thread" storage,
// registers __cxa_thread_atexit callback (LAB_0376d050).
pub static mut DAT_0491a421: bool = false;
pub static mut DAT_0491a430: i32 = 0;

/// Thread init for "Main Thread": sets the flag and registers thread-exit callback.
pub fn fun_0376c610() {
    unsafe {
        DAT_0491a421 = true;
    }
    // Thread-local storage setup and __cxa_thread_atexit registration
    // are platform-specific; full implementation requires reversing the
    // thread-local layout. The flag is set; the atexit registration is
    // deferred until the thread-local layout is mapped.
    unsafe {
        DAT_0491a430 += 1;
    }
}

// --- Reversed: FUN_037309d0 (0x037309d0) ---
// Original signature: `void FUN_037309d0(uint param_1)`
// Called by: FUN_007c9b90 (0x007c9b90) step 4, with 0x400000.
// Initialises scratch buffer (DAT_0491a168). param_1 = buffer size.
// Checks: (param_1 & 0x1f) == 0 (alignment). Errors if buffers already init.
pub static mut DAT_0491a168: u32 = 0;
pub static mut DAT_04917e19: bool = false;
pub static mut DAT_0491a16e: bool = false;
pub static mut DAT_0491a16f: bool = false;

/// Scratch buffer init. `param_1` = buffer size (0x400000 = 4 MB).
pub fn fun_037309d0(param_1: u32) {
    if unsafe { DAT_0491a168 } == 0 {
        let mut uvar1 = param_1;
        if (param_1 & 0x1f) != 0 && unsafe { DAT_04917e19 } && !unsafe { DAT_0491a16f } {
            // FUN_0371b730 abort: "Scratch buffer size should be a multiple of maxalign"
            panic!("scratch buffer size not aligned to maxalign");
        }
        unsafe {
            DAT_0491a168 = uvar1;
        }
    } else {
        let uvar1 = unsafe { DAT_0491a168 };
        if unsafe { DAT_04917e19 } && !unsafe { DAT_0491a16e } {
            // FUN_0371b730 abort: "Buffers already initialized!"
            panic!("buffers already initialized");
        }
        unsafe {
            DAT_0491a168 = uvar1;
        }
    }
}

// --- Reversed: FUN_02fd9e20 (0x02fd9e20) ---
// Original signature: `void FUN_02fd9e20(undefined *param_1)` (title string ptr)
// Called by: FUN_007c9b90 (0x007c9b90) step 6, with "Hearts of Iron IV".
// Body: `PTR_DAT_0463dc38 = param_1;` — stores the title pointer.
pub static mut PTR_DAT_0463dc38: Option<*const u8> = None;

/// Set application title: stores the title string pointer.
pub fn fun_02fd9e20(title: &str) {
    unsafe {
        PTR_DAT_0463dc38 = Some(title.as_ptr());
    }
}

// --- Reversed: FUN_0372d100 (0x0372d100) ---
// Original signature: `void FUN_0372d100(void)` (decompiled simplified;
//   original call passes argc/argv but the decompiled body is minimal)
// Called by: FUN_007c9b90 (0x007c9b90) step 5.
// Decompilation showed operator_new(0x28) — likely a small allocation or
// the decompiler collapsed a larger function. Needs re-examination.
pub fn fun_0372d100(_argc: u32, _argv: *const *const i8) {
    // TODO: re-examine decompilation — body appears truncated
    todo!("FUN_0372d100 (0x0372d100) decompilation incomplete")
}

// --- Unreversed (still todo!) ---

/// Original signature: `void FUN_0376c610(void)` — 0x0376c610
/// (partially reversed above; full thread-local layout still TODO)
/// Called by: FUN_007c9b90 step 3.

/// Original signature: `undefined4 FUN_0326a180(uint, long, void*)` — 0x0326a180
/// Called by: FUN_007c9b90 when -editor/--editor flag present.
pub fn fun_0326a180(_argc: i32, _argv: *const *const i8) {
    todo!("FUN_0326a180 (0x0326a180) not yet reversed")
}

/// Original signature: `void FUN_03719600(long)` — 0x03719600
/// Called by: FUN_007c9b90 when -error_title flag present.
pub fn fun_03719600(_argv: *const *const i8) {
    todo!("FUN_03719600 (0x03719600) not yet reversed")
}

/// Original signature: `void FUN_035ed4b0(int)` — 0x035ed4b0
/// Called by: FUN_007c9b90 with 1.
pub fn fun_035ed4b0(_param_1: i32) {
    todo!("FUN_035ed4b0 (0x035ed4b0) not yet reversed")
}

/// Original signature: `int thunk_FUN_032895e0(int)` — 0x032895e0
/// Called by: FUN_007c9b90 with 0x20.
pub fn thunk_fun_032895e0(_param_1: i32) -> i32 {
    todo!("thunk_FUN_032895e0 (0x032895e0) not yet reversed")
}

/// Original signature: `void FUN_03039640(void)` — 0x03039640
/// Called by: FUN_007c9b90 as final init.
pub fn fun_03039640() {
    todo!("FUN_03039640 (0x03039640) not yet reversed")
}

// --- Feature-flag globals ---
// These are the DAT_* globals set to 1 in FUN_007c9b90.
// TODO: map each to a named Rust static with its real semantic name.

#[allow(non_upper_case_globals)]
pub static mut DAT_0469f2f8: bool = false;
#[allow(non_upper_case_globals)]
pub static mut DAT_04827130: bool = false;

// NOTE: The remaining ~58 DAT_* flags are documented in decompiled_func.txt.
// Each must be declared here and given a semantic name once its consumer
// is reversed.
