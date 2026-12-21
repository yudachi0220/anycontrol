//! B1 print redirection controller side: create/remove the virtual printer
//! queue whose Standard TCP/IP port points at the local IPP server
//! (127.0.0.1:port). The queue shows up in every app's print dialog like a
//! normal network printer; spooled bytes land in our IPP server and ride the
//! AnyControl channel (direct or relay) to the host, which RAW-spools them
//! into the real printer.
//!
//! Queue creation uses the built-in Windows PrintManagement cmdlets
//! (Add-Printer/Remove-Printer) plus a registry-created Standard TCP/IP port;
//! needs elevation, same as the EasyTier plugin install flow.

use anyhow::{Context, Result};
use std::process::Command;

const MONITOR_PORTS_KEY: &str =
    r"SYSTEM\CurrentControlSet\Control\Print\Monitors\Standard TCP/IP Port\Ports";

/// Run a PowerShell script: directly when already elevated (service/SYSTEM
/// context), otherwise via a UAC prompt (RunAs).
fn run_elevated(script: &str) -> Result<()> {
    let dir = std::env::temp_dir();
    let path = dir.join(format!(
        "anycontrol-printredir-{}.ps1",
        std::process::id()
    ));
    std::fs::write(&path, script).context("write elevated script")?;
    let path_str = path.to_str().unwrap_or_default().to_string();
    let direct = Command::new("powershell")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", &path_str])
        .output();
    let direct_ok = matches!(&direct, Ok(o) if o.status.success());
    let _ = std::fs::remove_file(&path);
    if direct_ok {
        return Ok(());
    }
    std::fs::write(&path, script).context("write elevated script")?;
    let out = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            &format!(
                "$p = Start-Process powershell -Verb RunAs -Wait -PassThru -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File','{path_str}'; exit $p.ExitCode"
            ),
        ])
        .output()
        .context("run elevated powershell")?;
    let _ = std::fs::remove_file(&path);
    if out.status.success() {
        Ok(())
    } else {
        anyhow::bail!(
            "elevated script failed ({}): {}",
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        )
    }
}

/// Install the virtual queue (elevated: UAC prompt; port + queue in one script).
pub fn create_remote_queue(printer_name: &str, port: u16) -> Result<()> {
    let port_key = format!(r"HKLM\{MONITOR_PORTS_KEY}\IP_127.0.0.1:{port}");
    let script = format!(
        "$ErrorActionPreference = 'Stop'; if (Get-Printer -Name '{n}' -ErrorAction SilentlyContinue) {{ exit 0 }}; if (-not (Get-PrinterPort -Name 'IP_127.0.0.1:{p}' -ErrorAction SilentlyContinue)) {{ Add-PrinterPort -Name 'IP_127.0.0.1:{p}' -PrinterHostAddress '127.0.0.1' -PortNumber {p} }}; Add-Printer -Name '{n}' -DriverName 'Microsoft IPP Class Driver' -PortName 'IP_127.0.0.1:{p}'; Get-Printer -Name '{n}' | Select-Object -ExpandProperty Name",
        p = port,
        n = printer_name
    );
    let _ = port_key;
    run_elevated(&script)?;
    // 验证队列真的在 spooler 里（非终止错误不会改退出码，必须复查）。
    let check = Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            &format!("Get-Printer -Name '{printer_name}' -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Name"),
        ])
        .output();
    let present = matches!(&check, Ok(o) if o.status.success() && !String::from_utf8_lossy(&o.stdout).trim().is_empty());
    if !present {
        anyhow::bail!("queue {printer_name} not present after install");
    }
    crate::log!("printredir: queue {printer_name} created on port {port}");
    Ok(())
}

/// Uninstall the virtual queue (elevated: UAC prompt).
pub fn remove_remote_queue(printer_name: &str) -> Result<()> {
    let script = format!(
        "Remove-Printer -Name '{n}' -ErrorAction SilentlyContinue; 'removed'",
        n = printer_name
    );
    run_elevated(&script)?;
    crate::log!("printredir: queue {printer_name} removed");
    Ok(())
}
