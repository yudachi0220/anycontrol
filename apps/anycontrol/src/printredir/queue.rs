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
        "reg add \"{k}\" /v Hostname /t REG_SZ /d \"127.0.0.1\" /f | Out-Null; reg add \"{k}\" /v Port /t REG_SZ /d \"{p}\" /f | Out-Null; reg add \"{k}\" /v \"SNMP Enabled\" /t REG_SZ /d \"0\" /f | Out-Null; reg add \"{k}\" /v Protocol /t REG_SZ /d \"RAW\" /f | Out-Null; reg add \"{k}\" /v \"Port Number\" /t REG_SZ /d \"{p}\" /f | Out-Null; if (-not (Get-Printer -Name '{n}' -ErrorAction SilentlyContinue)) {{ Add-Printer -Name '{n}' -DriverName 'Microsoft IPP Class Driver' -PortName 'IP_127.0.0.1:{p}' }}; Get-Printer -Name '{n}' | Select-Object -ExpandProperty Name",
        k = port_key,
        p = port,
        n = printer_name
    );
    run_elevated(&script)?;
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
