# CrossScreen implementation plan

## Goal

Build a low-latency, local-network second-screen app for the two available platforms: Windows 11 and Linux Mint. A computer running CrossScreen as the **sender** creates an extra desktop display, captures only that display, and streams it to a **receiver** laptop for full-screen presentation. Either laptop can be the sender. Internet access is optional; both peers must be able to reach each other on the LAN.

The initial product supports one active direction at a time. Simultaneous extension in both directions, audio, remote input, and Wayland are later features. The receiver is initially a presentation endpoint, not an OS-recognized monitor. This distinction keeps the first real Extend implementation focused on creating and capturing a virtual monitor on the sender.

## Current repository state

The repository has no application source, build files, README, or existing implementation to preserve. This plan establishes the project structure and decisions before code is added.

## Product behavior and boundaries

### First release

- Pair two devices on the same LAN without a cloud account or internet connection.
- Start either device as sender or receiver; allow reversing roles.
- Sender can create, configure, enable, and remove one virtual monitor.
- User can set the OS display mode to **Extend** and move windows onto that monitor.
- Receiver displays the remote monitor full-screen, with an escape path to exit.
- Stream video with low latency and hardware-accelerated H.264 when available, with a software fallback.
- Show connection state, selected display, resolution, frame rate, and actionable errors.
- Protect the stream and pairing session; do not silently accept arbitrary LAN peers.
- Work entirely over the local network. Internet relay and cloud signaling are out of scope.

### Explicitly deferred

- Windows and Linux Wayland sender support in the first release.
- Simultaneous bidirectional extension, audio, remote keyboard/mouse, clipboard, multi-peer, relay through the internet, and unattended service mode.
- Supporting every GPU, Linux compositor, kernel, and Windows configuration at launch.

## Architecture

Keep the desktop/network product logic shared, and isolate OS display integration behind small platform interfaces.

```text
CrossScreen UI + session controller (Rust)
  ├── Pairing / local discovery / control protocol
  ├── WebRTC media session (GStreamer webrtcbin; H.264)
  ├── Sender backend interface
  │    ├── Windows: IddCx UMDF driver + user-mode frame/encode bridge
  │    └── Linux X11: EVDI + libevdi userspace bridge
  └── Receiver renderer (GStreamer decode → native GPU-backed surface)
```

### Shared application and wire protocol

- Use Rust for the app, session state machine, pairing UI, device discovery, configuration, and platform-backend orchestration.
- Use GStreamer for capture/encode/decode/media transport integration. Use `webrtcbin` for H.264 over WebRTC; prefer hardware encoders/decoders and fall back to software. Keep the media pipeline replaceable behind an internal interface.
- Use a small versioned control protocol over an authenticated WebRTC data channel after pairing. Before media setup, run signaling locally on the initiating device using a temporary TCP listener; advertise it with mDNS/DNS-SD and provide manual IP/port entry as fallback.
- Use ICE host candidates for LAN connectivity. Do not require STUN/TURN for the LAN-only release. Permit configuring the app through Windows Firewall and Linux firewall rules; report blocked connectivity clearly.
- Pair with a short-lived one-time code or QR code. Derive session credentials during authenticated pairing, and rely on WebRTC DTLS-SRTP for media protection. Store no permanent shared secret in the first release.
- Negotiate supported resolutions, frame rates, codec profile, and whether hardware codec paths are available before starting the stream.

### Platform interfaces

Keep display-driver APIs out of the shared Rust controller. Define a narrow backend contract such as:

```text
DisplayBackend
  enumerate_capabilities() -> capabilities
  create_virtual_display(config) -> display_id
  set_mode(display_id, mode)
  start_frame_delivery(display_id) -> frame stream
  stop_frame_delivery(display_id)
  remove_virtual_display(display_id)
```

Frame delivery should use GPU surfaces/handles where practical, or bounded shared-memory buffers where cross-process GPU sharing is unavailable. Never put network I/O or slow encoding work on a driver callback thread. Use a bounded queue and drop stale frames to favor freshness over latency.

### Windows 11 backend

- Implement a user-mode Windows Driver Framework (UMDF) Indirect Display Driver with IddCx. Start from Microsoft’s IddSample and retain its power, hot-plug, monitor-mode, and swap-chain lifecycle patterns.
- Declare a conservative initial mode set (start at 1920×1080, 60 Hz; add lower bandwidth modes after measurement).
- Process frames from the IddCx swap chain and hand them to a user-session service/app through a documented IPC boundary. The service owns encoding and networking; the driver does not own sockets or UI.
- Package driver and app separately during development. Driver install requires administrator approval and Windows test-signing in a development machine/VM; production distribution requires a properly signed driver package and installation flow.
- Provide an explicit remove/rollback path and recover the display configuration if the app exits or the driver stops.
- Use Microsoft’s sample as a learning base, not as production-ready driver code; complete its TODOs and validate watchdog/power/hot-plug behavior.

### Linux Mint backend

- First target Cinnamon/X11. Confirm the target Mint version, session type, GPU, kernel, and display stack before selecting the EVDI build/package.
- Use EVDI as the virtual display/DRM bridge and its userspace API (`libevdi`) to receive display updates. Package/manage the module separately from the unprivileged app. Load/configure the module before the graphical session when required; do not promise reliable hot-add on every X server.
- On X11, configure the output through the desktop display stack and verify that Cinnamon offers it as a normal extendable monitor. If EVDI is unavailable on the target hardware, investigate GPU-provided virtual outputs as a secondary supported path; do not silently fall back to an isolated dummy X server and call that desktop extension.
- Treat kernel module compatibility and packaging as release gates. Provide a diagnostic bundle and safe disable/uninstall instructions.
- Wayland is a later backend, because output creation and frame access are controlled by each compositor; do not assume XRandR applies there.

### Receiver

- Receiver is an ordinary CrossScreen app window, not a display driver. It renders decoded frames borderless/full-screen on the selected physical screen and exposes a reliable exit shortcut.
- Begin with a bounded decode queue and GPU-backed rendering. Display the stream’s actual resolution and avoid unnecessary scaling. Cursor is included in the video initially; independent cursor transport can be evaluated later.
- The user can choose which physical screen hosts the receiver window. Keep the receiver controllable through a small overlay/shortcut.

## Repository layout to create

```text
README.md
IMPLEMENTATION_PLAN.md
LICENSE
docs/
  architecture.md
  protocol.md
  windows-driver.md
  linux-evdi.md
  security.md
  release-and-support.md
app/                         # Rust workspace: UI, session, protocol, media orchestration
platform/windows/driver/     # IddCx UMDF driver (C++/WDK)
platform/windows/bridge/     # user-session IPC/frame bridge
platform/linux/evdi-bridge/  # libevdi integration and packaging helpers
packaging/windows/
packaging/linux/
```

Keep generated driver binaries, signing material, and build outputs out of source control.

## Delivery phases and exit criteria

Estimates assume one experienced developer with both laptops available. Ranges include implementation and focused manual verification; driver signing/distribution and hardware-specific issues can extend them.

### Phase 0 — Hardware and platform feasibility (2–4 days)

- Record Windows edition/build, GPU and driver; Linux Mint version, desktop/session (`XDG_SESSION_TYPE`), kernel, GPU/driver, `xrandr --query`, and LAN/firewall setup.
- Prove a Windows virtual monitor can be installed and extended using a known IddCx driver sample/package in a development environment.
- Prove a Linux X11 virtual output appears in Cinnamon Display Settings and windows can be moved onto it. Evaluate EVDI against the actual kernel/GPU.
- Measure a normal screen stream between these exact machines using an off-the-shelf local test path to identify Wi-Fi throughput/latency limits.
- **Exit:** select supported hardware/session matrix; decide whether EVDI works on this Mint machine. If not, stop and resolve Linux backend feasibility before committing to full cross-platform estimates.

### Phase 1 — Repository foundation and receiver prototype (3–5 days)

- Create the Rust workspace, app shell, logging/configuration, shared display/session types, and backend interface.
- Build a receiver that can render a generated/test video stream full-screen and exit safely.
- Write the versioned control/media protocol and threat model before pairing is implemented.
- **Exit:** receiver starts/stops cleanly and can render a sustained test stream without unbounded memory growth.

### Phase 2 — LAN pairing and media transport (1–2 weeks)

- Implement local discovery and manual address fallback; temporary local signaling; authenticated pairing; WebRTC host-candidate connection; DTLS-SRTP media.
- Build sender-side ordinary-display capture adapters for early end-to-end work, using Windows Graphics Capture and an X11 capture path. These are for transport development, not Extend mode.
- Add H.264 hardware codec selection and software fallback, adaptive resolution/frame-rate controls, and frame freshness/drop policy.
- **Exit:** either OS can stream an ordinary screen to the other laptop on an internet-disconnected LAN; connection failures are diagnosable.

### Phase 3 — Windows 11 Extend sender (3–8 weeks)

- Fork/adapt the IddCx sample into a dedicated driver project; enumerate a monitor and supported modes.
- Verify Windows Extend arrangement and hot-plug/start/stop/reboot recovery before connecting streaming.
- Implement swap-chain to user-mode bridge and feed only virtual-monitor frames into the media pipeline.
- Implement install, upgrade, uninstall, rollback, logging, and firewall UX.
- **Exit:** drag application windows to the virtual monitor and see them on Linux receiver for a 30-minute session; no stuck virtual output after normal exit/reboot; CPU/GPU/latency targets met on the target laptop.

### Phase 4 — Linux Mint X11 Extend sender (2–6 weeks)

- Build/package a compatible EVDI module and libevdi frame bridge for the selected Mint kernel; automate load/attach/detach safely.
- Integrate the output into the existing Cinnamon X11 session, verify Display Settings extend/placement, and stream EVDI updates to the Windows receiver.
- Document Secure Boot/module signing implications and recovery if the module fails to load.
- **Exit:** drag windows onto the EVDI output and see them on Windows receiver for a 30-minute session; normal stop/reboot leaves the desktop usable.

### Phase 5 — Hardening and two-way role support (2–4 weeks)

- Exercise Windows→Linux and Linux→Windows sender roles; make role switching explicit and reliable.
- Cover loss/rejoin, Wi-Fi changes, sleep/resume, resolution changes, firewall prompts, app crash, and module/driver restart.
- Add resource limits, structured logs with secrets/frame contents excluded, connection statistics, settings, and support diagnostics.
- **Exit:** defined compatibility matrix passes the manual acceptance checklist on the target devices and a second representative device per OS if available.

### Phase 6 — Release readiness (2–6+ weeks, parallel where possible)

- Establish driver signing, Windows installer/update/rollback, Linux package/module strategy, licenses/notices for Rust/GStreamer/EVDI components, and upgrade path.
- Confirm supported codecs and patent/licensing implications for intended distribution regions; choose GStreamer packaging strategy.
- Write installation/recovery docs and publish a compatibility table. Run security review of pairing, LAN exposure, and driver/app IPC.
- **Exit:** fresh install, pairing, stream, upgrade, removal, and recovery all work from documented steps on supported machines.

### Overall estimate

- **Private two-laptop usable build:** about **2–4 months** of focused work for one experienced developer, assuming phase 0 confirms both virtual-display paths and excluding long external signing/approval waits.
- **Polished distributable product:** about **3–6+ months**, especially if supporting multiple GPU/kernel combinations or public driver distribution.
- A receive-only video-window demo can be delivered much sooner (roughly 1–3 days), but it does not satisfy Extend mode.

## Performance and reliability targets

Treat these as initial goals to measure and revise after phase 0:

- 1920×1080 at 60 fps on a strong LAN where hardware codecs exist; allow a 30 fps or lower resolution mode for weaker laptops/Wi-Fi.
- Aim for under 100 ms glass-to-glass latency on a clean local Wi-Fi network; report measured latency rather than guaranteeing it across routers.
- Keep sender/receiver queues bounded (at most a few frames) and discard old frames under load.
- Recover from a brief network interruption without requiring display-driver reinstall; offer a clear Stop/Remove action if a driver backend hangs.
- Never run encoding/network operations in a Windows driver callback or Linux kernel module.

## Security and privacy requirements

- Require an explicit accept action/code on the receiver for every new peer; bind the code to a short pairing window.
- Encrypt media with WebRTC DTLS-SRTP and authenticate signaling/pairing. Do not expose an unauthenticated listening stream port.
- Bind discovery/signaling to LAN interfaces where possible, validate peer addresses, rate-limit pairing attempts, and close temporary listeners after setup.
- Show a persistent “sharing” indicator and immediate stop control. Never start streaming at login by default.
- Keep captured frames and pairing tokens out of logs. Document firewall ports and network visibility.
- Do not expose the LAN-only signaling service through router port forwarding.

## Acceptance checklist for the first complete release

- Either laptop can start as sender, with the other as receiver; role reversal works.
- On Windows sender, Windows Display Settings shows a virtual monitor and Extend works; closing the app removes or cleanly disables it.
- On Linux sender, Cinnamon/X11 Display Settings shows the virtual output and Extend works; stopping the app/module restores a usable desktop.
- A window moved to the virtual display appears on the receiver at the chosen screen and is readable during normal typing/scrolling.
- Connection works with internet unplugged on the same router/LAN, and the UI explains firewall/client-isolation failures.
- An unpaired LAN peer cannot view the stream; accepted sessions use encrypted media; stopping immediately ends transmission.
- Resolution changes, receiver close, sender close, temporary Wi-Fi drop, sleep/resume, app restart, and reboot have documented outcomes and recovery steps.
- CPU/GPU use, frame rate, latency, and dropped frames are visible or collectable for troubleshooting.
- Installer/update/uninstall and driver/module rollback are verified on a clean supported setup.

## Immediate next actions

1. Capture the phase-0 machine details from both laptops and check that the Linux session is X11.
2. Run the virtual-output feasibility spike on each OS before building the UI or full media stack.
3. Decide the exact first supported Linux Mint release/kernel and Windows build; record unsupported setups.
4. Create architecture/protocol/security docs and initialize the Rust workspace only after those feasibility results.

## Primary technical references

- Microsoft, [Indirect Display Driver Model overview](https://learn.microsoft.com/en-us/windows-hardware/drivers/display/indirect-display-driver-model-overview)
- Microsoft, [IddCx sample](https://learn.microsoft.com/en-us/samples/microsoft/windows-driver-samples/indirect-display-driver-sample/)
- Microsoft, [Windows.Graphics.Capture](https://learn.microsoft.com/en-us/windows/uwp/audio-video-camera/screen-capture)
- DisplayLink, [EVDI project](https://github.com/DisplayLink/evdi) and [module setup notes](https://github.com/DisplayLink/evdi/blob/main/module/README.md)
- Wayland project, [architecture](https://wayland.freedesktop.org/)
