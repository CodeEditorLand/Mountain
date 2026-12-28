$ErrorActionPreference='Stop'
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
	public static string List(int ownPID) {
		var Out = new StringBuilder();
		EnumWindows((h, l) => {
			if (!IsWindowVisible(h)) return true;
			int Len = GetWindowTextLength(h);
			if (Len <= 0) return true;
			uint PID; GetWindowThreadProcessId(h, out PID);
			if (PID == (uint)ownPID) return true;
			var Title = new StringBuilder(Len + 1);
			GetWindowText(h, Title, Title.Capacity);
			if (Title.Length == 0) return true;
			RECT R; GetWindowRect(h, out R);
			Out.Append(h.ToInt64()).Append('\u001f').Append(PID).Append('\u001f')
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
	$ProcID = [int]$Parts[1]
	$Icon = $null
	try {
		$Proc = Get-Process -ID $ProcID -ErrorAction Stop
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
	if ($Icon) { $Row.iconDataURL = $Icon }
	$Rows += [pscustomobject]$Row
}
ConvertTo-JSON -InputObject @($Rows) -Compress -Depth 5
