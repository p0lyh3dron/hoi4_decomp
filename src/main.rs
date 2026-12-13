//! # Hearts of Iron IV — Rust Reconstruction
//!
//! Top-level entry point mirroring the original binary's `entry` (0x007c6b50).
//!
//! Reverse-engineering progress is documented per-function with the original
//! address, signature, and the functions called in its body. Unreversed callees
//! are declared in their respective modules and marked `TODO: reverse`.

mod engine;
mod game;
mod platform;

/// Original signature: `void entry(undefined8 param_1, undefined8 param_2)`
/// Address: 0x007c6b50
///
/// C-runtime entry. Calls `__libc_start_main(FUN_007c6c40, param_2,
/// &stack0x00000008, 0, 0, param_1, auStack_8)` then enters an infinite
/// loop (the process is expected to exit via `exit()` inside the program).
///
/// In Rust the runtime handles `__libc_start_main` equivalent; we delegate
/// directly to the reconstructed main.
fn main() {
    // argc/argv are provided by the Rust runtime; the original receives them
    // as param_1 (argc) and param_2 (argv) from __libc_start_main.
    let args: Vec<String> = std::env::args().collect();
    let argc = args.len() as u32;
    // Keep argv alive for the lifetime of main (mirrors stack0x00000008).
    let argv: Vec<*const i8> = args
        .iter()
        .map(|s| s.as_ptr() as *const i8)
        .collect();
    game::fun_007c6c40(argc, argv.as_ptr() as *const *const i8);
}
