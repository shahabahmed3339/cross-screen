# CrossScreen implementation progress

Last updated: 2026-12-19

## Milestone status

| Milestone | Status | Notes |
|---|---|---|
| Repository foundation | Done | Rust CLI, README, ignores, plan, progress tracker |
| Phase 0: target-machine diagnostics | In progress | Mint report received; Windows source sync succeeded, but local C++ linker setup is missing |
| Phase 0: virtual-display feasibility | In progress | Mint has no EVDI module and no active virtual output; IddCx path remains unconfirmed |
| Phase 1: receiver prototype | Not started | |
| Phase 2: secure LAN pairing and media | Not started | |
| Phase 3: Windows Extend sender | Not started | |
| Phase 4: Linux Mint Extend sender | Not started | |
| Phase 5: hardening and role switching | Not started | |
| Phase 6: release readiness | Not started | |

## Done

- Added the implementation plan, scope, platform architecture, milestones, and acceptance criteria in [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md).
- Added a Rust CLI foundation and `crossscreen doctor` diagnostics for Linux and Windows.
- Added project README and build-output ignores.
- Collected diagnostics for this workspace's development machine: Linux Mint 22.3, X11 session, AMD Cezanne/Radeon Vega with `amdgpu`, kernel 7.0.0-44-generic. GStreamer WebRTC and FFmpeg/libx264 are installed.
- Received the user's logged-in Mint report, confirming Linux Mint 22.3 Cinnamon/X11, AMD Radeon Graphics (Cezanne/Renoir), kernel 7.0.0-44-generic, 1920x1080 panel, and no loaded/detected EVDI module. The GPU-reported HDMI/DisplayPort outputs are disconnected; no virtual output is currently present.
- Added Windows 11 diagnostic run steps to [README.md](README.md), including the need to run in native PowerShell and transfer source rather than Linux build artifacts.
- Windows first-build output confirms Cargo recognizes the project and compiles the Rust source, but linking stops because `link.exe` is missing. The unused Linux helper warning is fixed with a Linux-only compile gate.
- `cargo check --offline` succeeds; `cargo run --offline -- doctor` runs successfully on this development host.

## In progress

- Phase 0: virtual-display feasibility on the actual laptops.
- Phase 0: recording exact Windows 11 and Linux Mint target-machine details.
- CLI diagnostics implementation; Windows report still needs to be run on the Windows laptop.

## Remaining

- Evaluate Linux virtual output feasibility on the confirmed Mint machine. EVDI is not currently installed/loaded, and the physical GPU outputs are disconnected; choose and document a compatible EVDI installation path or another viable X11 approach.
- Install/activate the Windows MSVC C++ toolchain, then rerun `cargo run -- doctor` on Windows 11 and share its report.
- Confirm each laptop's virtual display path before locking the driver/backend scope.
- Implement receiver, local pairing/signaling, secure media transport, Windows IddCx sender, Linux EVDI sender, role switching, packaging, and release documentation. See the phased exit criteria in [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md).

## Current blockers / unknowns

- No hardware diagnostics have been supplied for the two target laptops; the Linux facts above describe the development host only and may not be the target Mint laptop.
- The Windows virtual monitor path and Linux EVDI compatibility with the target kernel/session are unverified.
- The app currently collects diagnostics only; it does not stream video or create virtual displays.
