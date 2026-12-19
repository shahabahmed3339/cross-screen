# CrossScreen

CrossScreen is a planned local-network second-screen app for Windows 11 and Linux Mint. The sender creates a virtual monitor and streams that monitor to a receiver laptop. Internet access is not required when both peers can communicate over the same LAN.

The project is at its initial feasibility stage. See [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md) for architecture and milestones and [IMPLEMENTATION_PROGRESS.md](IMPLEMENTATION_PROGRESS.md) for the live status.

## Current command

Build and run the diagnostic report:

```sh
cargo run -- doctor
```

Run `crossscreen.exe doctor` on Windows 11. The report collects OS, GPU, display, virtual-display, and media-stack information. It does not collect screen contents or Wi-Fi passwords.

## Run the diagnostics on Windows 11

The project does not have a prebuilt Windows executable yet. Copy or clone the project source to the Windows laptop, then build it there. Do not copy the Linux `target/` folder; Cargo creates a Windows executable on the Windows machine.

1. Install Rust using [rustup](https://rust-lang.org/tools/install). If prompted, install the Microsoft C++ Build Tools and select **Desktop development with C++**.
2. Open a new PowerShell window and confirm `cargo --version` works.
3. Open the project folder in PowerShell, then run:

   ```powershell
   cargo run -- doctor
   ```

4. Paste the resulting report back into the project conversation.

Run this in native Windows PowerShell, not a WSL terminal. WSL reports its Linux environment rather than Windows.

If the project has been pushed to a Git host, clone its repository URL on Windows. This working copy currently has no configured Git remote, so until one is set up, transfer the project folder (excluding `target/`) by USB or a private file share. Include `Cargo.toml`, `Cargo.lock` if present, `src/`, and the Markdown files.

## Current scope

No streaming or virtual display driver has been implemented yet. The next gate is confirming that the target Windows machine can use an IddCx virtual display and the target Mint machine can expose an EVDI display in its active X11 desktop.
