use std::env;
use std::process::{Command, Stdio};

fn main() {
    let command = env::args().nth(1).unwrap_or_else(|| "help".to_owned());
    match command.as_str() {
        "doctor" => doctor(),
        "help" | "--help" | "-h" => usage(),
        other => {
            eprintln!("Unknown command: {other}\n");
            usage();
            std::process::exit(2);
        }
    }
}

fn usage() {
    println!(
        "CrossScreen 0.1.0\n\nUsage:\n  crossscreen doctor   Collect display-backend diagnostics\n  crossscreen help     Show this help"
    );
}

fn doctor() {
    println!("CrossScreen diagnostics");
    println!("=======================");

    #[cfg(target_os = "linux")]
    linux_doctor();

    #[cfg(target_os = "windows")]
    windows_doctor();

    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    println!("Platform: unsupported for the current prototype");

    println!("\nShare this report when asking for implementation support.");
    println!("It does not include Wi-Fi passwords or captured screen content.");
}

#[cfg(target_os = "linux")]
fn linux_doctor() {
    println!("Platform: Linux");
    println!(
        "Kernel: {}",
        first_line(command_output("uname", &["-sr"]), "unavailable")
    );
    println!(
        "Session type: {}",
        env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "unknown".into())
    );
    println!(
        "Desktop: {}",
        env::var("XDG_CURRENT_DESKTOP").unwrap_or_else(|_| "unknown".into())
    );

    if let Ok(info) = std::fs::read_to_string("/etc/linuxmint/info") {
        println!(
            "Linux Mint: {}",
            info.lines()
                .find(|line| line.starts_with("RELEASE="))
                .unwrap_or("release not found")
                .trim_start_matches("RELEASE=")
        );
        println!(
            "Mint codename: {}",
            info.lines()
                .find(|line| line.starts_with("CODENAME="))
                .unwrap_or("codename not found")
                .trim_start_matches("CODENAME=")
        );
    } else {
        println!("Linux Mint: not detected");
    }

    println!("\nGraphics:");
    print_probe("GPU and display driver", "inxi", &["-c", "0", "-Gxx"]);
    println!("\nX11 outputs:");
    print_probe("xrandr --query", "xrandr", &["--query"]);
    println!("\nEVDI:");
    print_probe("loaded module", "sh", &["-c", "grep -w evdi /proc/modules"]);
    print_probe("module metadata", "modinfo", &["-F", "version", "evdi"]);
    print_probe(
        "EVDI device count",
        "sh",
        &["-c", "cat /sys/devices/evdi/count"],
    );

    println!("\nMedia components:");
    print_probe("GStreamer version", "gst-launch-1.0", &["--version"]);
    print_probe(
        "GStreamer WebRTC plugin",
        "sh",
        &["-c", "gst-inspect-1.0 webrtcbin 2>/dev/null | head -n 8"],
    );
    print_probe("FFmpeg version", "ffmpeg", &["-version"]);
    print_probe(
        "H.264 encoders",
        "sh",
        &[
            "-c",
            "ffmpeg -hide_banner -encoders 2>/dev/null | grep -E 'h264_(vaapi|qsv|nvenc)|libx264' | head -8",
        ],
    );
}

#[cfg(target_os = "windows")]
fn windows_doctor() {
    println!("Platform: Windows");
    let script = r#"$ErrorActionPreference='SilentlyContinue';
      'Windows: ' + (Get-CimInstance Win32_OperatingSystem | Select-Object -ExpandProperty Caption);
      'Build: ' + (Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion').CurrentBuild;
      'GPU:'; Get-CimInstance Win32_VideoController | Select-Object Name,DriverVersion | Format-Table -HideTableHeaders;
      'Displays:'; Get-CimInstance Win32_DesktopMonitor | Select-Object Name,ScreenWidth,ScreenHeight | Format-Table -HideTableHeaders;
      'IddCx-related drivers:'; Get-CimInstance Win32_PnPSignedDriver | Where-Object {$_.DeviceName -match 'Indirect|Virtual Display'} | Select-Object DeviceName,DriverVersion | Format-Table -HideTableHeaders"#;
    print_probe(
        "OS, GPU, displays, and indirect-display drivers",
        "powershell.exe",
        &["-NoProfile", "-NonInteractive", "-Command", script],
    );
}

fn print_probe(label: &str, program: &str, args: &[&str]) {
    match command_output(program, args) {
        Some(output) if !output.trim().is_empty() => {
            let summary = output.lines().take(24).collect::<Vec<_>>().join("\n");
            println!("{label}:\n{}", indent(summary.trim()));
        }
        _ => println!("{label}: unavailable or no result"),
    }
}

fn command_output(program: &str, args: &[&str]) -> Option<String> {
    let result = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !result.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&result.stdout).into_owned())
}

#[cfg(target_os = "linux")]
fn first_line(output: Option<String>, fallback: &str) -> String {
    output
        .and_then(|value| value.lines().next().map(str::to_owned))
        .unwrap_or_else(|| fallback.to_owned())
}

fn indent(value: &str) -> String {
    value
        .lines()
        .map(|line| format!("  {line}"))
        .collect::<Vec<_>>()
        .join("\n")
}
