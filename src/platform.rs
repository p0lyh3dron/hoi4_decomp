//! Platform / main-loop layer.
//!
//! These functions form the tail of the startup sequence and run for the
//! lifetime of the process.
//!
//! Call chain:
//!   FUN_007c9b90 (0x007c9b90)
//!     ├─ ... init ...
//!     ├─ FUN_007d7900()  — main game loop (does not return)
//!     └─ FUN_007d78e0()  — shutdown (does not return, unreachable after loop)

/// Original signature: `void FUN_007d7900(void)` — Address: 0x007d7900
/// Called by: FUN_007c9b90 (0x007c9b90) as the main game loop.
/// Does not return (runs until process exit).
/// Calls: TODO (not yet decompiled) — this is the core game loop: event
///        polling, simulation tick, rendering, present.
pub fn fun_007d7900() {
    // TODO: reverse — main game loop
    // The original enters an infinite loop here; in Rust we approximate
    // with a loop that will be filled in once the body is reversed.
    todo!("FUN_007d7900 (0x007d7900) not yet reversed")
}

/// Original signature: `void FUN_007d78e0(void)` — Address: 0x007d78e0
/// Called by: FUN_007c9b90 (0x007c9b90) after the main loop (unreachable
/// in practice because the loop does not return).
/// Shutdown / cleanup.
pub fn fun_007d78e0() {
    todo!("FUN_007d78e0 (0x007d78e0) not yet reversed")
}
