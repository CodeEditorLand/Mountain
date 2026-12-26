//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Media::Windows_App_Windows::Fn: Windows_App_Windows

/// Enumerates visible top-level application windows on Windows through
/// PowerShell; `None` when the script fails.
#[cfg(windows)]
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc) fn Fn()

-> Option<Vec<Value>> {

	let OwnPID = std::process::id();

	// The script returns one row per visible titled top-level window in
	// `EnumWindows` order. Each row is
	// `hwnd\x1fpid\x1fleft\x1ftop\x1fwidth\x1fheight\x1ftitle` and is turned
	// into the `INativeAppWindow` JSON shape in PowerShell so the title and
	// icon never pass through a shell command line.
	let Script = r##"$ErrorActionPreference='Stop'
try { [Console]::OutputEncoding = [System.Text.Encoding]::UTF8 } catch { }
Add-Type -AssemblyName System.Drawing
Add-Type -TypeDefinition @'
using System;
using System.Text;
using System.Runtime.InteropServices;
public static class LandAppWindows {
	public delegate bool EnumProc(IntPtr hWnd, IntPtr lParam);
	[DllImport("user32.dll")] static extern bool EnumWindows(EnumProc cb, IntPtr lParam);
	[DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr hWnd);
	[DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr hWnd, StringBuilder sb, int max);
	[DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetWindowTextLength(IntPtr hWnd);
	[DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint pid);
	[DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr hWnd, out RECT r);
	[StructLayout(LayoutKind.Sequential)] struct RECT { public int Left, Top, Right, Bottom; }
	public static string List(int ownPid) {
		var Out = new StringBuilder();
		EnumWindows((h, l) => {
			if (!IsWindowVisible(h)) return true;
			int Len = GetWindowTextLength(h);
			if (Len <= 0) return true;
			uint Pid; GetWindowThreadProcessId(h, out Pid);
			if (Pid == (uint)ownPid) return true;
			var Title = new StringBuilder(Len + 1);
			GetWindowText(h, Title, Title.Capacity);
			if (Title.Length == 0) return true;
			RECT R; GetWindowRect(h, out R);
			Out.Append(h.ToInt64()).Append('\u001f').Append(Pid).Append('\u001f')
				.Append(R.Left).Append('\u001f').Append(R.Top).Append('\u001f')
				.Append(R.Right - R.Left).Append('\u001f').Append(R.Bottom - R.Top).Append('\u001f')
				.Append(Title.ToString().Replace('\u001f', ' ').Replace('\r', ' ').Replace('\n', ' ')).Append('\n');
			return true;
		}, IntPtr.Zero);
		return Out.ToString();
	}
}
'@
$Rows = @()
foreach ($Line in ([LandAppWindows]::List(__OWN__) -split "`n")) {
	if ([string]::IsNullOrWhiteSpace($Line)) { continue }
	$Parts = $Line -split ([char]31)
	if ($Parts.Length -lt 7) { continue }
	$ProcId = [int]$Parts[1]
	$Icon = $null
	try {
		$Proc = Get-Process -Id $ProcId -ErrorAction Stop
		if ($Proc.Path) {
			$Ico = [System.Drawing.Icon]::ExtractAssociatedIcon($Proc.Path)
			if ($Ico) {
				$Bmp = $Ico.ToBitmap()
				$Stream = New-Object System.IO.MemoryStream
				$Bmp.Save($Stream, [System.Drawing.Imaging.ImageFormat]::Png)
				$Icon = 'data:image/png;base64,' + [Convert]::ToBase64String($Stream.ToArray())
				$Stream.Dispose(); $Bmp.Dispose(); $Ico.Dispose()
			}
		}
	} catch { }
	$Row = [ordered]@{
		sourceId = 'window:' + $Parts[0] + ':0'
		title = $Parts[6]
		bounds = [ordered]@{ x = [int]$Parts[2]; y = [int]$Parts[3]; width = [int]$Parts[4]; height = [int]$Parts[5] }
	}
	if ($Icon) { $Row.iconDataUrl = $Icon }
	$Rows += [pscustomobject]$Row
}
ConvertTo-Json -InputObject @($Rows) -Compress -Depth 5"##
	.replace("__OWN__", &OwnPID.to_string());

	let Output = crate::ProcessManagement::HiddenCommand::Std("powershell")
		.args(["-NoProfile", "-NonInteractive", "-Command", &Script])
		.output()
		.ok()?;

	if !Output.status.success() {
		return None;
	}

	let Text = String::from_utf8_lossy(&Output.stdout).trim().to_string();

	if Text.is_empty() {
		return Some(Vec::new());
	}

	let Parsed:Value = serde_json::from_str(&Text).ok()?;

	let Rows = match Parsed {
		Value::Array(Rows) => Rows,

		Value::Object(_) => vec![Parsed],

		_ => return None,
	};

	let mut Windows:Vec<Value> = Vec::new();

	for Row in Rows {
		let SourceID = Row
			.get("sourceId")
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

		if SourceID.is_empty() {
			continue;
		}

		let mut Entry = json!({
			"sourceId": SourceID,
			"title": Row.get("title").and_then(Value::as_str).unwrap_or(""),
		});

		if let Some(Bounds) = Row.get("bounds").filter(|Each| Each.is_object())

		{
			Entry["bounds"] = Bounds.clone();
		}

		if let Some(Icon) = Row.get("iconDataUrl").and_then(Value::as_str) {
			if !Icon.is_empty() {
				Entry["iconDataUrl"] = json!(Icon);
			}
		}

		Windows.push(Entry);
	}

	Some(Windows)
}

use std::{
	collections::BTreeMap,
	io::Write,
	path::PathBuf,
	sync::{Mutex, OnceLock},
};

use serde_json::{Value, json};

use tauri::{AppHandle, Manager};

use crate::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::{ ArgBool::Fn as ArgBool, ArgString::Fn as ArgString };
