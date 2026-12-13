# AGENTS.md — HOI4 Decompilation Project

## Task

Reverse-engineer **Hearts of Iron IV** (Clausewitz engine, version 1.20.2.0
"Ethiopia" fix) into a Rust binary that runs using the symlinked game assets
at `game/` → Steam HOI4 install. No stubs; exit condition is the game running
properly in the reconstructed Rust binary.

## Repository layout

- `src/` — Rust reconstruction (Cargo project). Only committed source.
- `REVERSE_ENGINEERING.md` — call graph and phased roadmap.
- `game/` — symlink to HOI4 install (gitignored, never commit).
- `ghidra_proj7/` — Ghidra project (1.8 GB, full auto-analysis complete, gitignored).
- `ghidra_scripts/` — Ghidra post-analysis scripts (gitignored).
- `decompiled_*.txt` — decompiled function output (gitignored).

## Environment

- Ghidra 12.1.4 at `/home/p0ly/Applications/Ghidra`
- JDK 27 at `/usr/lib/jvm/java-27-openjdk`
- Rust 1.98 (edition 2024), cargo
- REA (reverse-engineer-anything) 6.7.0, registered for Copilot CLI + VS Code
- HOI4 binary: `game/hoi4` (72 MB stripped ELF64 PIE, x86-64)
- HOI4 libs: `libPDXSDK.so`, `libsteam_api.so`

## How to reverse engineer

### 1. Ghidra analysis

**Critical:** `/tmp` is only 1.8 GB. Ghidra's db page cache writes to
`java.io.tmpdir`. Must redirect to a larger filesystem:

```bash
export GHIDRA_HEADLESS_MAXMEM=4G
export GHIDRA_HEADLESS_JAVA_OPTIONS="-Djava.io.tmpdir=/home/p0ly/Desktop/Rust/hoi4_rust/ghidra_tmp"
export GHIDRA_INSTALL_DIR=/home/p0ly/Applications/Ghidra
export JAVA_HOME=/usr/lib/jvm/java-27-openjdk
$GHIDRA_INSTALL_DIR/support/analyzeHeadless <proj_dir> proj -import game/hoi4 -noanalysis -overwrite
```

Full analysis (auto-analysis) takes ~30-60 min for this binary. The project
is saved only at the end. Monitor with `du -sh <proj_dir>`.

### 2. Decompiling a function

Write a Ghidra Java script in `ghidra_scripts/` that extends `GhidraScript`,
uses `DecompInterface` to decompile a function by address, and writes output
to a file. Run via:

```bash
$GHIDRA_INSTALL_DIR/support/analyzeHeadless <proj_dir> proj \
  -process hoi4 -noanalysis \
  -scriptPath /home/p0ly/Desktop/Rust/hoi4_rust/ghidra_scripts \
  -postScript <ScriptName>.java
```

The `-scriptPath` flag is required (Ghidra does not search arbitrary dirs).
Script class name must match the filename.

### 3. Translating to Rust

For each decompiled function:
1. Create a Rust function with the original address in a doc comment.
2. Document the original signature (C types → Rust types).
3. Document every function called in the body (address + best-guess name).
4. Implement the logic, replacing `todo!()` calls to unreversed callees.
5. Unreversed callees are declared in `engine.rs` / `game.rs` / `platform.rs`
   with `todo!()` bodies naming their address.
6. Update `REVERSE_ENGINEERING.md` call graph and phase status.

### 4. Rust project

- Build: `cargo build`
- Run: `cargo run` (panics at first unreversed `todo!()`)
- Only `src/`, `Cargo.toml`, `Cargo.lock`, `REVERSE_ENGINEERING.md`,
  `.gitignore`, `README.md` are committed.

## Current progress

### Phase 1 — Startup (IN PROGRESS)

| Function | Address | Status |
|---|---|---|
| `entry` | 0x007c6b50 | ✅ Reversed |
| `FUN_007c6c40` | 0x007c6c40 | ✅ Reversed |
| `FUN_007c9b90` | 0x007c9b90 | ✅ Reversed (game main) |
| `FUN_007df5c0` | 0x007df5c0 | ✅ Reversed (sets startup timestamp) |
| `FUN_0371b720` | 0x0371b720 | ✅ Reversed (stores init callback) |
| `FUN_007c8e50` | 0x007c8e50 | ✅ Reversed (init callback, flag checks) |
| `FUN_0376c610` | 0x0376c610 | ✅ Reversed (thread init "Main Thread") |
| `FUN_037309d0` | 0x037309d0 | ✅ Reversed (scratch buffer init, 4MB) |
| `FUN_0372d100` | 0x0372d100 | ⚠️ Partial — decomp shows operator_new(0x28), needs re-exam |
| `FUN_02fd9e20` | 0x02fd9e20 | ✅ Reversed (stores title ptr) |
| `FUN_0326a180` | 0x0326a180 | ⬜ TODO — editor mode |
| `FUN_03719600` | 0x03719600 | ⬜ TODO — error title |
| `FUN_035ed4b0` | 0x035ed4b0 | ⬜ TODO — post-init |
| `thunk_FUN_032895e0` | 0x032895e0 | ⬜ TODO — thunk |
| `FUN_03039640` | 0x03039640 | ⬜ TODO — final init |
| `FUN_007d7900` | 0x007d7900 | ⬜ TODO — main game loop |
| `FUN_007d78e0` | 0x007d78e0 | ⬜ TODO — shutdown |

### Phase 2 — Main loop (FUN_007d7900) ⬜ Not started
Event polling, simulation tick, rendering, present.

### Phase 3 — Subsystems ⬜ Not started
File I/O, asset loading, scripting engine (Paradox format via jomini),
graphics (OpenGL), audio, networking (Steam).

### Phase 4 — Simulation (HOI4-specific) ⬜ Not started
Countries, economy, military, diplomacy, research, focus trees, events.

## Next steps

1. ~~Decompile `FUN_007df5c0`~~ ✅ Done — sets startup timestamp.
2. ~~Decompile `FUN_0371b720` + `FUN_007c8e50`~~ ✅ Done.
3. ~~Decompile `FUN_0376c610`~~ ✅ Done — thread init.
4. ~~Decompile `FUN_037309d0`~~ ✅ Done — scratch buffer (4MB).
5. ~~Decompile `FUN_02fd9e20`~~ ✅ Done — stores title ptr.
6. Re-examine `FUN_0372d100` (0x0372d100) — decompilation appears truncated.
7. Decompile `FUN_0326a180` (0x0326a180) — editor mode.
8. Decompile `FUN_03719600` (0x03719600) — error title.
9. Decompile `FUN_035ed4b0` (0x035ed4b0) — post-init.
10. Decompile `thunk_FUN_032895e0` (0x032895e0) — thunk.
11. Decompile `FUN_03039640` (0x03039640) — final init.
12. Decompile `FUN_007d7900` (0x007d7900) — main game loop (Phase 2).
13. Implement each reversed function in Rust, replacing `todo!()`.
14. Map the ~60 `DAT_*` feature flags to named globals.
