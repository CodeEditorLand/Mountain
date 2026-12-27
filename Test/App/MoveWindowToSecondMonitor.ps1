param(
    [int]$ProcessId = 0,
    [switch]$Maximize
)

# Move the main window of a running Mountain test app to the non-primary display.
# Does not activate the window. DPI scaling may shrink the physical size; the
# negative X coordinate is what places it on the second monitor.
Add-Type -AssemblyName System.Windows.Forms -ErrorAction SilentlyContinue

Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public class LandWin32Window {
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool SetWindowPos(IntPtr hWnd, IntPtr hWndInsertAfter, int X, int Y, int cx, int cy, uint uFlags);
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool GetWindowRect(IntPtr hWnd, out RECT lpRect);
    [DllImport("user32.dll")]
    public static extern bool ShowWindow(IntPtr hWnd, int nCmdShow);
    [DllImport("user32.dll")]
    public static extern bool SetProcessDpiAwarenessContext(IntPtr value);
    public struct RECT { public int Left; public int Top; public int Right; public int Bottom; }
}
'@

# Make this PowerShell process per-monitor DPI aware so Screen.WorkingArea is
# in physical pixels: DISPLAY2 work area is (-1080,0) 1080x1872 on this host.
try { [LandWin32Window]::SetProcessDpiAwarenessContext([IntPtr](-4)) | Out-Null } catch {}

$screen = [System.Windows.Forms.Screen]::AllScreens | Where-Object { -not $_.Primary } | Select-Object -First 1
if (-not $screen) { throw 'No secondary monitor found.' }
$work = $screen.WorkingArea

$procs = if ($ProcessId -gt 0) {
    Get-Process -Id $ProcessId -ErrorAction Stop
} else {
    Get-Process Mountain -ErrorAction SilentlyContinue
}
$procs = @($procs | Where-Object { $_.MainWindowHandle -ne 0 })
if ($procs.Count -eq 0) { throw 'No Mountain window found.' }

foreach ($p in $procs) {
    $h = [IntPtr]$p.MainWindowHandle
    # SWP_NOZORDER (0x0004) | SWP_NOACTIVATE (0x0010)
    [LandWin32Window]::SetWindowPos($h, [IntPtr]::Zero, $work.X, $work.Y, $work.Width, $work.Height, 0x0004 -bor 0x0010) | Out-Null
    if ($Maximize) {
        [LandWin32Window]::ShowWindow($h, 3) | Out-Null
    }
    $r = New-Object LandWin32Window+RECT
    [LandWin32Window]::GetWindowRect($h, [ref]$r) | Out-Null
    "PID=$($p.Id) monitor=$($screen.DeviceName) rect=($($r.Left),$($r.Top))-$($r.Right),$($r.Bottom) size=$($r.Right-$r.Left)x$($r.Bottom-$r.Top)"
}
