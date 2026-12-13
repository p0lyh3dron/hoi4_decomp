//! Game-level entry and main loop.
//!
//! Call chain (top → bottom):
//!   entry (0x007c6b50)
//!     └─ __libc_start_main → FUN_007c6c40 (0x007c6c40)
//!          └─ FUN_007c9b90 (0x007c9b90)   [game main]
//!               ├─ FUN_007df5c0            [engine init, TODO]
//!               ├─ FUN_0371b720(FUN_007c8e50) [register callback, TODO]
//!               ├─ FUN_0376c610            [init, TODO]
//!               ├─ FUN_037309d0(0x400000)  [init, TODO]
//!               ├─ FUN_0372d100(argc, argv) [arg parse, TODO]
//!               ├─ FUN_02fd9e20("Hearts of Iron IV") [set title, TODO]
//!               ├─ CLI flag handling: -editor/--editor, -error_title, -dump_script_doc
//!               ├─ FUN_035ed4b0(1)        [TODO]
//!               ├─ thunk_FUN_032895e0(0x20) [TODO]
//!               ├─ FUN_03039640()         [TODO]
//!               ├─ FUN_007d7900()         [main game loop, does not return, TODO]
//!               └─ FUN_007d78e0()         [shutdown, does not return, TODO]

use crate::engine;
use crate::platform;

/// Original signature: `void FUN_007c6c40(void)`
/// Address: 0x007c6c40
///
/// Thin wrapper: calls `FUN_007c9b90()` and returns.
/// Called by: `__libc_start_main` (from `entry` at 0x007c6b50).
/// Calls: FUN_007c9b90 (0x007c9b90).
pub fn fun_007c6c40(_argc: u32, _argv: *const *const i8) {
    fun_007c9b90(_argc, _argv);
}

/// Original signature: `undefined4 FUN_007c9b90(uint param_1, long param_2)`
/// Address: 0x007c9b90
///
/// Game main entry. Initialises the engine, parses CLI arguments, sets
/// feature flags, then enters the main loop (which does not return).
///
/// Called by: FUN_007c6c40 (0x007c6c40).
/// Calls (in order):
///   - FUN_007df5c0()              — engine subsystem init (TODO: reverse)
///   - FUN_0371b720(FUN_007c8e50) — register init callback (TODO: reverse)
///   - FUN_0376c610()              — init (TODO: reverse)
///   - FUN_037309d0(0x400000)      — init with 0x400000 (TODO: reverse)
///   - FUN_0372d100(argc, argv)    — argument parsing (TODO: reverse)
///   - FUN_02fd9e20("Hearts of Iron IV") — set window/application title (TODO)
///   - FUN_015a2f80 / FUN_015a2fa0  — string-container helpers (TODO)
///   - FUN_0326a180(argc, argv, &container) — editor-mode handler (TODO)
///   - FUN_03719600(argv)          — error-title handler (TODO)
///   - FUN_035ed4b0(1)             — (TODO: reverse)
///   - thunk_FUN_032895e0(0x20)    — (TODO: reverse)
///   - FUN_03039640()              — (TODO: reverse)
///   - FUN_007d7900()              — main game loop (does not return, TODO)
///   - FUN_007d78e0()              — shutdown (does not return, TODO)
///
/// Global flags set to 1 (feature toggles): DAT_046b6df8, DAT_046b7408,
/// DAT_0464ea08, DAT_0464ea14, DAT_0464eab4, DAT_0464eabc, DAT_046522d4,
/// DAT_0464ee10, DAT_0464fd7c, DAT_0464ee5c, DAT_0464ea00, DAT_0464ef64,
/// DAT_0464ebc0, DAT_0464ef94, DAT_04652504, DAT_04652228, DAT_0465225c,
/// DAT_046522b4, DAT_046522e8, DAT_04652304, DAT_04652670, DAT_0464efa0,
/// DAT_046523f4, DAT_0465228c, DAT_0464ca14, DAT_0464ee40, DAT_04652338,
/// DAT_04652320, DAT_046a0c90, DAT_04651880, DAT_0464edfc, DAT_046523dc,
/// DAT_0465168c, DAT_0464f5a0, DAT_0464f5a8, DAT_04652318, DAT_046522c8,
/// DAT_0464e168, DAT_0464e1c4, DAT_046522dc, DAT_046516ec, DAT_046516f8,
/// DAT_046517b8, DAT_0464f590, DAT_04652310, DAT_0464e9cc, DAT_0464e9d8,
/// DAT_0464fe28, DAT_0464fe04, DAT_0464fe0c, DAT_0464fe1c, DAT_0464fecc,
/// DAT_0464fed4, DAT_0469f2f8, DAT_04827130.
pub fn fun_007c9b90(argc: u32, argv: *const *const i8) -> u32 {
    // --- Engine initialisation ---
    engine::fun_007df5c0();
    engine::fun_0371b720(engine::fun_007c8e50);
    engine::fun_0376c610();
    engine::fun_037309d0(0x0040_0000);

    // --- Argument parsing ---
    let argc_i = argc as i32;
    // FUN_0372d100(argc, argv) — TODO: reverse argument parsing
    engine::fun_0372d100(argc, argv);

    // FUN_02fd9e20("Hearts of Iron IV") — set application title
    engine::fun_02fd9e20("Hearts of Iron IV");

    // --- CLI flag handling ---
    // The original iterates argv looking for:
    //   "-editor" / "--editor"  → editor mode (FUN_0326a180)
    //   "-error_title"           → error-title handler (FUN_03719600), returns 0
    //   "-dump_script_doc"       → sets local_38 = 1
    let mut dump_script_doc = false;
    if argc > 0 {
        for i in 0..argc {
            let arg = unsafe {
                let ptr = *argv.add(i as usize);
                if ptr.is_null() {
                    continue;
                }
                std::ffi::CStr::from_ptr(ptr).to_string_lossy()
            };
            if arg == "-editor" || arg == "--editor" {
                // FUN_015a2f80(&local_228); FUN_0326a180(...); FUN_015a2fa0(&local_228);
                // TODO: implement editor-mode entry
                engine::fun_0326a180(argc_i, argv);
                return 0; // editor mode returns early
            }
            if arg == "-error_title" {
                // FUN_03719600(argv); return 0;
                engine::fun_03719600(argv);
                return 0;
            }
            if arg == "-dump_script_doc" {
                dump_script_doc = true;
            }
        }
    }
    let _ = dump_script_doc;

    // --- Feature-flag globals ---
    // All DAT_* globals set to 1 in the original. These are feature toggles
    // for game systems. TODO: map each to a named Rust static/const.
    // (See decompiled_func.txt for the full list of ~60 flags.)

    // --- Post-init ---
    // DAT_0469f2f8 = 1; DAT_04827130 = 1;
    unsafe { engine::DAT_0469f2f8 = true; }
    unsafe { engine::DAT_04827130 = true; }

    // FUN_035ed4b0(1)
    engine::fun_035ed4b0(1);
    // thunk_FUN_032895e0(0x20)
    engine::thunk_fun_032895e0(0x20);
    // FUN_03039640()
    engine::fun_03039640();

    // --- Main game loop (does not return) ---
    // FUN_007d7900()
    platform::fun_007d7900();
    // FUN_007d78e0() — unreachable in original (loop above does not return)
    platform::fun_007d78e0();

    0
}
