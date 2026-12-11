# 0011: Platform and performance contract

## Status

Accepted. Phase 4 decision, 2026-12-10.

## Context

The original is a 32-bit Direct3D 9 game. OpenFNV targets 64-bit Linux and Windows and must define its supported envelope without pretending that every platform difference is parity.

## Decision

- Targets are Linux x86_64 with Vulkan 1.3 and Windows 10 22H2 or later with DX12. Windows XP, Vista and 7 are out of scope; that is a recorded platform-envelope break.
- Minimum tier: 4 cores, 8 GB RAM and 2 GB VRAM at 1080p30. Reference tier: 6 cores, 16 GB RAM and 6 GB VRAM at 1080p60. Recommended tier: 8 cores, 32 GB RAM and 8 GB VRAM at 1440p60.
- Default frame cap is 60 fps with vsync. 120/144 Hz is an extension, not a parity requirement.
- Memory and load targets are provisional until measured on the release build: 5 s to menu, 10 s to interactive, no 50 ms stall. The local machine is the reference machine; release builds are not measured in CI yet.
- Windowed and fullscreen are parity. Borderless, 21:9 and multi-monitor are documented extensions.
- Xbox/XInput is required and user-testable. DirectInput and PlayStation controllers are best effort and not user-testable here. Controller behaviour is Player 1 only; deadzones and response are measured.
- Crash reports and minidumps stay local; a daily run log and non-zero exits are required. No telemetry. A missing required asset is fatal; optional assets warn and skip with a known difference.
- 64-bit may use address space, cache headroom, native x64 Rapier and internal handle/timer width. It may not widen FormIDs, raise the 255-plugin cap, change the RNG or clock, use f64 gameplay maths, or change streaming, LOD or AI for memory.
- Rapier `enhanced-determinism` is enabled for tests, not as a gameplay requirement.
- Release enforcement uses a performance harness, a minimum-tier gate, and a known-difference ledger with an owner and expiry for every platform-envelope difference.
- OpenGL and software adapters are diagnostic-only, not supported release targets.

## Consequences

The supported envelope is explicit, so a platform difference cannot silently become a parity claim. Performance targets stay provisional until the release build measures them. Controller support is honest about what can be tested here.
