# Hearts of Iron IV — Reverse Engineering Roadmap

## Status

Ghidra project: `ghidra_proj7/` (1.8 GB, full auto-analysis complete).
Decompiled functions: `decompiled_entry.txt`, `decompiled_main.txt`, `decompiled_func.txt`.

## Call graph (top → bottom)

```
entry (0x007c6b50)                          [REVERSED]
  └─ __libc_start_main
       └─ FUN_007c6c40 (0x007c6c40)         [REVERSED]
            └─ FUN_007c9b90 (0x007c9b90)    [REVERSED]
                 ├─ FUN_007df5c0            [REVERSED] sets startup timestamp
                 ├─ FUN_0371b720(cb)        [REVERSED] stores init callback in DAT_04917e20
                 │    └─ FUN_007c8e50       [REVERSED] init callback (flag checks)
                 ├─ FUN_0376c610            [REVERSED] thread init "Main Thread"
                 ├─ FUN_037309d0(0x400000)  [REVERSED] scratch buffer init (4MB)
                 ├─ FUN_0372d100(argc,argv) [PARTIAL] decomp truncated
                 ├─ FUN_02fd9e20(title)     [REVERSED] stores title ptr
                 ├─ (CLI flags)              [PARTIAL] -editor/--editor, -error_title, -dump_script_doc
                 ├─ FUN_035ed4b0(1)         [TODO]
                 ├─ thunk_FUN_032895e0(0x20)[TODO]
                 ├─ FUN_03039640()          [TODO] final init
                 ├─ FUN_007d7900()          [TODO] main game loop (no return)
                 └─ FUN_007d78e0()          [TODO] shutdown (no return)
```

## Reversal order (top → bottom)

### Phase 1 — Startup (CURRENT)
1. `entry` (0x007c6b50) ✅ — C runtime entry, calls __libc_start_main
2. `FUN_007c6c40` (0x007c6c40) ✅ — thin wrapper → FUN_007c9b90
3. `FUN_007c9b90` (0x007c9b90) ✅ — game main: init, arg parse, flags, main loop
4. `FUN_007df5c0` (0x007df5c0) — engine subsystem init (NEXT)
5. `FUN_007c8e50` (0x007c8e50) — init callback
6. `FUN_0376c610` (0x0376c610) — init
7. `FUN_037309d0` (0x037309d0) — init with 0x400000
8. `FUN_0372d100` (0x0372d100) — argument parsing
9. `FUN_02fd9e20` (0x02fd9e20) — set title "Hearts of Iron IV"
10. `FUN_0326a180` (0x0326a180) — editor mode
11. `FUN_03719600` (0x03719600) — error title
12. `FUN_035ed4b0` (0x035ed4b0) — post-init
13. `thunk_FUN_032895e0` (0x032895e0) — thunk
14. `FUN_03039640` (0x03039640) — final init
15. `FUN_007d7900` (0x007d7900) — main game loop
16. `FUN_007d78e0` (0x007d78e0) — shutdown

### Phase 2 — Main loop (FUN_007d7900)
- Event polling (SDL)
- Simulation tick (HOI4 game logic)
- Rendering (Clausewitz renderer)
- Present

### Phase 3 — Subsystems
- File I/O / asset loading (uses symlinked game/ assets)
- Scripting engine (Paradox script format, parsed via jomini)
- Graphics (OpenGL, already linked)
- Audio
- Networking (multiplayer, Steam)

### Phase 4 — Simulation (HOI4-specific)
- Country/economy
- Military (units, combat, AI)
- Diplomacy
- Research/production
- Focus trees
- Events/decisions

## Next steps
1. Decompile FUN_007df5c0 (engine init) — use the Ghidra script approach
2. Decompile FUN_007d7900 (main loop) — the core of the engine
3. Map the ~60 DAT_* feature flags to their consumers
4. Begin implementing reversed functions in Rust, replacing `todo!()` with real logic
