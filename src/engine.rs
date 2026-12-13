//! Engine-level subsystem initialisation.
//!
//! These functions are called by the game main (`FUN_007c9b90`) during
//! startup. They are declared here with their original addresses and
//! signatures; bodies are `TODO: reverse` until decompiled and translated.
//!
//! Reverse-engineering order (top → bottom):
//!   1. FUN_007df5c0      — engine subsystem init
//!   2. FUN_0371b720      — register init callback (takes FUN_007c8e50)
//!   3. FUN_0376c610      — init
//!   4. FUN_037309d0      — init with 0x400000
//!   5. FUN_0372d100      — argument parsing
//!   6. FUN_02fd9e20      — set application title
//!   7. FUN_0326a180      — editor-mode handler
//!   8. FUN_03719600      — error-title handler
//!   9. FUN_035ed4b0      — post-init step
//!  10. thunk_FUN_032895e0 — thunk
//!  11. FUN_03039640      — final init before main loop
//!  12. FUN_007c8e50      — init callback (passed to FUN_0371b720)

/// Original signature: `void FUN_007df5c0(void)` — Address: 0x007df5c0
/// Called by: FUN_007c9b90 (0x007c9b90) step 1.
/// Calls: TODO (not yet decompiled).
pub fn fun_007df5c0() {
    // TODO: reverse — engine subsystem initialisation
    todo!("FUN_007df5c0 (0x007df5c0) not yet reversed")
}

/// Original signature: `void FUN_0371b720(void (*callback)(void))` — Address: 0x0371b720
/// Called by: FUN_007c9b90 (0x007c9b90) step 2, with FUN_007c8e50.
/// Calls: registers `callback` for later invocation during init.
pub fn fun_0371b720(_callback: fn()) {
    // TODO: reverse — register init callback
    todo!("FUN_0371b720 (0x0371b720) not yet reversed")
}

/// Original signature: `void FUN_007c8e50(void)` — Address: 0x007c8e50
/// Passed as callback to FUN_0371b720.
/// Calls: TODO (not yet decompiled).
pub fn fun_007c8e50() {
    todo!("FUN_007c8e50 (0x007c8e50) not yet reversed")
}

/// Original signature: `void FUN_0376c610(void)` — Address: 0x0376c610
/// Called by: FUN_007c9b90 (0x007c9b90) step 3.
pub fn fun_0376c610() {
    todo!("FUN_0376c610 (0x0376c610) not yet reversed")
}

/// Original signature: `void FUN_037309d0(uint param_1)` — Address: 0x037309d0
/// Called by: FUN_007c9b90 (0x007c9b90) step 4, with 0x400000.
pub fn fun_037309d0(_param_1: u32) {
    todo!("FUN_037309d0 (0x037309d0) not yet reversed")
}

/// Original signature: `void FUN_0372d100(uint param_1, long param_2)` — Address: 0x0372d100
/// Called by: FUN_007c9b90 (0x007c9b90) step 5 (argc, argv).
/// Parses command-line arguments.
pub fn fun_0372d100(_argc: u32, _argv: *const *const i8) {
    todo!("FUN_0372d100 (0x0372d100) not yet reversed")
}

/// Original signature: `void FUN_02fd9e20(char *title)` — Address: 0x02fd9e20
/// Called by: FUN_007c9b90 (0x007c9b90) step 6, with "Hearts of Iron IV".
/// Sets the application/window title.
pub fn fun_02fd9e20(_title: &str) {
    todo!("FUN_02fd9e20 (0x02fd9e20) not yet reversed")
}

/// Original signature: `undefined4 FUN_0326a180(uint param_1, long param_2, void *container)` — Address: 0x0326a180
/// Called by: FUN_007c9b90 (0x007c9b90) when -editor/--editor flag is present.
/// Editor-mode entry point.
pub fn fun_0326a180(_argc: i32, _argv: *const *const i8) {
    todo!("FUN_0326a180 (0x0326a180) not yet reversed")
}

/// Original signature: `void FUN_03719600(long argv)` — Address: 0x03719600
/// Called by: FUN_007c9b90 (0x007c9b90) when -error_title flag is present.
pub fn fun_03719600(_argv: *const *const i8) {
    todo!("FUN_03719600 (0x03719600) not yet reversed")
}

/// Original signature: `void FUN_035ed4b0(int param_1)` — Address: 0x035ed4b0
/// Called by: FUN_007c9b90 (0x007c9b90) with 1.
pub fn fun_035ed4b0(_param_1: i32) {
    todo!("FUN_035ed4b0 (0x035ed4b0) not yet reversed")
}

/// Original signature: `int thunk_FUN_032895e0(int param_1)` — Address: 0x032895e0 (thunk)
/// Called by: FUN_007c9b90 (0x007c9b90) with 0x20.
pub fn thunk_fun_032895e0(_param_1: i32) -> i32 {
    todo!("thunk_FUN_032895e0 (0x032895e0) not yet reversed")
}

/// Original signature: `void FUN_03039640(void)` — Address: 0x03039640
/// Called by: FUN_007c9b90 (0x007c9b90) as final init before main loop.
pub fn fun_03039640() {
    todo!("FUN_03039640 (0x03039640) not yet reversed")
}

// --- Feature-flag globals ---
// These are the DAT_* globals set to 1 in FUN_007c9b90.
// TODO: map each to a named Rust static with its real semantic name
// (requires reversing the functions that read them).

/// DAT_0469f2f8 — feature flag, set to 1 during init
#[allow(non_upper_case_globals)]
pub static mut DAT_0469f2f8: bool = false;
/// DAT_04827130 — feature flag, set to 1 during init
#[allow(non_upper_case_globals)]
pub static mut DAT_04827130: bool = false;

// NOTE: The remaining ~58 DAT_* flags (DAT_046b6df8, DAT_046b7408, etc.)
// are documented in decompiled_func.txt. Each must be declared here and
// given a semantic name once its consumer is reversed.
