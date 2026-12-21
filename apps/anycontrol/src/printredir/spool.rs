//! B1 print redirection host side: spool raw document bytes into a real
//! printer (USB or network alike). Implemented as a thin wrapper around a
//! PowerShell P/Invoke script (winspool.drv OpenPrinter/StartDocPrinter/
//! WritePrinter/EndDocPrinter, datatype RAW) — avoids brittle rust bindings
//! and is directly testable on device.

use anyhow::{Context, Result};
use std::process::Command;

const SPOOL_PS: &str = r#"
param([string]$Printer, [string]$File)
$src = @'
using System;
using System.Runtime.InteropServices;
public static class Winspool {
  [DllImport("winspool.drv", CharSet = CharSet.Unicode, SetLastError = true)]
  public static extern bool OpenPrinter(string name, out IntPtr h, IntPtr d);
  [DllImport("winspool.drv", CharSet = CharSet.Unicode, SetLastError = true)]
  public static extern uint StartDocPrinter(IntPtr h, uint level, ref DocInfo1W d);
  [DllImport("winspool.drv", CharSet = CharSet.Unicode, SetLastError = true)]
  public static extern bool WritePrinter(IntPtr h, byte[] buf, uint n, out uint w);
  [DllImport("winspool.drv", SetLastError = true)]
  public static extern bool EndDocPrinter(IntPtr h);
  [DllImport("winspool.drv")]
  public static extern bool ClosePrinter(IntPtr h);
  [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
  public struct DocInfo1W { public string pDocName; public string pOutputFile; public string pDataType; }
}
'@
Add-Type -TypeDefinition $src
$h = [IntPtr]::Zero
if (-not [Winspool]::OpenPrinter($Printer, [ref]$h, [IntPtr]::Zero)) { throw "OpenPrinter failed: $([System.Runtime.InteropServices.Marshal]::GetLastWin32Error())" }
$doc = New-Object Winspool+DocInfo1W
$doc.pDocName = "AnyControlRemotePrint"
$doc.pDataType = "RAW"
$id = [Winspool]::StartDocPrinter($h, 1, [ref]$doc)
if ($id -eq 0) { throw "StartDocPrinter failed" }
$bytes = [System.IO.File]::ReadAllBytes($File)
$w = [uint32]0
$ok = [Winspool]::WritePrinter($h, $bytes, [uint32]$bytes.Length, [ref]$w)
[void][Winspool]::EndDocPrinter($h)
[void][Winspool]::ClosePrinter($h)
if (-not $ok -or $w -ne $bytes.Length) { throw "WritePrinter short: $w/$($bytes.Length)" }
Write-Output "ok $w"
"#;

/// Spool the file at `path` into printer `printer` as RAW.
pub fn spool_raw_file(printer: &str, path: &str) -> Result<()> {
    let out = Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            SPOOL_PS,
            printer,
            path,
        ])
        .output()
        .context("run spool powershell")?;
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if out.status.success() && text.starts_with("ok") {
        return Ok(());
    }
    anyhow::bail!(
        "spool failed: {}",
        String::from_utf8_lossy(&out.stderr).trim()
    )
}

/// List installed printer names (PowerShell Get-Printer).
pub fn list_printers() -> Result<Vec<String>> {
    let out = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", "Get-Printer | ForEach-Object { $_.Name }"])
        .output()
        .context("run Get-Printer")?;
    if !out.status.success() {
        anyhow::bail!("Get-Printer failed: {}", String::from_utf8_lossy(&out.stderr).trim());
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect())
}