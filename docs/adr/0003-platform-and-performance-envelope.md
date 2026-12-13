# 0003 Platform and performance envelope

- **Status:** Accepted
- **Date:** 2026-12-13

## Context

The original is a 32-bit Direct3D 9 game for Windows. OpenFNV targets 64-bit Linux and Windows today, with macOS planned. The platform envelope has to be explicit so a platform difference cannot silently become a parity claim.

## Decision

- Current targets: Linux x86_64 with Vulkan 1.3, and Windows 10 22H2 or later with DX12 or Vulkan. macOS is planned; it is not a supported target until it is tested and added to this ADR. Windows XP, Vista and 7 are out of scope.
- Provisional performance tiers, until measured on a release build:
  - minimum: 4 cores, 8 GB RAM, 2 GB VRAM, 1080p at 30 fps
  - reference: 6 cores, 16 GB RAM, 6 GB VRAM, 1080p at 60 fps
  - recommended: 8 cores, 32 GB RAM, 8 GB VRAM, 1440p at 60 fps
- Default frame cap is 60 fps with vsync. 120 Hz and 144 Hz are extensions, not parity requirements.
- Provisional load targets: 5 seconds to menu, 10 seconds to interactive, no 50 ms stall. A release build measures them; CI does not.
- Windowed and fullscreen are parity. Borderless, 21:9 and multi-monitor are documented extensions.
- Xbox and XInput controllers are required and testable. DirectInput and PlayStation controllers are best effort. Controller behaviour is Player 1 only; deadzones and response are measured.
- Crash reports and minidumps stay local. A daily run log and non-zero exits are required. There is no telemetry.
- A missing required asset is fatal. An optional asset warns and skips, with a known difference.
- 64-bit builds may use address space, cache headroom, native 64-bit physics and wider internal handles and timers. They may not widen FormIDs, raise the 255-plugin cap, change the RNG or clock, use `f64` gameplay maths, or change streaming, LOD or AI for memory.
- Physics determinism features are enabled for tests, not as a gameplay requirement.
- Release enforcement uses a performance harness, a minimum-tier gate, and a known-difference ledger with an owner and expiry for every platform-envelope difference.
- OpenGL and software adapters are diagnostic-only, not supported release targets.

## Alternatives

- Treat every platform difference as acceptable. It hides parity gaps.
- Require identical performance across tiers. It blocks development hardware and is not testable.
- Delay the envelope until release. It lets accidental platform breaks become architecture.

## Consequences

The supported envelope is explicit. A platform difference cannot silently become a parity claim, and performance targets stay provisional until a release build measures them. macOS joins the envelope through a later amendment, not by being assumed.
