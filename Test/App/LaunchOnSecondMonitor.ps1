param(
    [Parameter(Mandatory = $true)][string]$ExePath,
    [string]$WorkingDirectory = '',
    [int]$CdpPort = 0,
    [int]$TimeoutSeconds = 60,
    [int]$SettleSeconds = 45,
    [hashtable]$Environment = @{}
)

# Launch a packaged debug app WITHOUT activating it and place it on the
# non-primary display. The process is created hidden (STARTUPINFO
# SW_HIDE), then its main window is moved to DISPLAY2 and shown with
# SW_SHOWNOACTIVATE. Do not use Start-Process / app.activate() for tests.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms -ErrorAction SilentlyContinue

Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.Runtime.InteropServices;
using System.Text;

public static class LandNoFocusLaunch {
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    public struct STARTUPINFO {
        public int cb;
        public string lpReserved;
        public string lpDesktop;
        public string lpTitle;
        public int dwX;
        public int dwY;
        public int dwXSize;
        public int dwYSize;
        public int dwXCountChars;
        public int dwYCountChars;
        public int dwFillAttribute;
        public int dwFlags;
        public short wShowWindow;
        public short cbReserved2;
        public IntPtr lpReserved2;
        public IntPtr hStdInput;
        public IntPtr hStdOutput;
        public IntPtr hStdError;
    }

    [StructLayout(LayoutKind.Sequential)]
    public struct PROCESS_INFORMATION {
        public IntPtr hProcess;
        public IntPtr hThread;
        public int dwProcessId;
        public int dwThreadId;
    }

    [StructLayout(LayoutKind.Sequential)]
    public struct RECT { public int Left; public int Top; public int Right; public int Bottom; }

    [StructLayout(LayoutKind.Sequential)]
    public struct POINT { public int X; public int Y; }

    [StructLayout(LayoutKind.Sequential)]
    public struct WINDOWPLACEMENT {
        public int length;
        public int flags;
        public int showCmd;
        public POINT ptMinPosition;
        public POINT ptMaxPosition;
        public RECT rcNormalPosition;
    }

    public delegate bool EnumWindowsProc(IntPtr hWnd, IntPtr lParam);

    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern bool CreateProcessW(string lpApplicationName, string lpCommandLine, IntPtr lpProcessAttributes, IntPtr lpThreadAttributes, bool bInheritHandles, uint dwCreationFlags, IntPtr lpEnvironment, string lpCurrentDirectory, ref STARTUPINFO lpStartupInfo, out PROCESS_INFORMATION lpProcessInformation);

    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool CloseHandle(IntPtr hObject);

    [DllImport("user32.dll")]
    static extern bool EnumWindows(EnumWindowsProc lpEnumFunc, IntPtr lParam);

    [DllImport("user32.dll")]
    static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint lpdwProcessId);

    [DllImport("user32.dll")]
    static extern bool IsWindow(IntPtr hWnd);

    [DllImport("user32.dll")]
    static extern bool GetWindowRect(IntPtr hWnd, out RECT lpRect);

    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    static extern int GetClassName(IntPtr hWnd, StringBuilder lpClassName, int nMaxCount);

    [DllImport("user32.dll")]
    static extern bool SetWindowPos(IntPtr hWnd, IntPtr hWndInsertAfter, int X, int Y, int cx, int cy, uint uFlags);

    [DllImport("user32.dll")]
    static extern bool ShowWindow(IntPtr hWnd, int nCmdShow);

    [DllImport("user32.dll")]
    static extern bool GetWindowPlacement(IntPtr hWnd, ref WINDOWPLACEMENT lpwndpl);

    [DllImport("user32.dll")]
    static extern bool SetWindowPlacement(IntPtr hWnd, ref WINDOWPLACEMENT lpwndpl);

    [DllImport("user32.dll")]
    public static extern bool SetProcessDpiAwarenessContext(IntPtr value);

    public static int Launch(string AppPath, string Cwd) {
        STARTUPINFO si = new STARTUPINFO();
        si.cb = Marshal.SizeOf(typeof(STARTUPINFO));
        si.dwFlags = 0x00000001; // STARTF_USESHOWWINDOW
        si.wShowWindow = 0;      // SW_HIDE
        PROCESS_INFORMATION pi;
        // Inherit the caller's hidden console. Mountain's startup helpers
        // (`cmd`, `reg`, `tasklist`, `wmic`, ...) are console programs; if
        // Mountain has no console (DETACHED_PROCESS) each helper opens a new
        // visible Windows Terminal window. With bInheritHandles=false no
        // stdio pipes are inherited, so the launcher shell can still return.
        uint flags = 0;
        bool ok = CreateProcessW(AppPath, null, IntPtr.Zero, IntPtr.Zero, false, flags, IntPtr.Zero, Cwd, ref si, out pi);
        if (!ok) throw new Win32Exception(Marshal.GetLastWin32Error(), "CreateProcessW failed");
        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);
        return pi.dwProcessId;
    }

    public static IntPtr FindMainWindow(uint pid) {
        IntPtr Best = IntPtr.Zero;
        long BestArea = 0;
        IntPtr Fallback = IntPtr.Zero;
        long FallbackArea = 0;
        EnumWindows(delegate(IntPtr hWnd, IntPtr lParam) {
            uint Owner;
            GetWindowThreadProcessId(hWnd, out Owner);
            if (Owner != pid) return true;
            RECT R;
            if (!GetWindowRect(hWnd, out R)) return true;
            long W = R.Right - R.Left;
            long H = R.Bottom - R.Top;
            if (W < 200 || H < 200) return true;
            StringBuilder ClassName = new StringBuilder(256);
            GetClassName(hWnd, ClassName, 256);
            string Cls = ClassName.ToString();
            long Area = W * H;
            // The real Tauri main window has class "Tauri Window". Helper
            // windows such as "tray_icon_app" or "#32770" message boxes must
            // never be moved/shown in its place.
            if (Cls == "Tauri Window") {
                if (Area > BestArea) { BestArea = Area; Best = hWnd; }
                return true;
            }
            if (Cls == "tray_icon_app" || Cls == "#32770" || Cls == "IME" || Cls == "MSCTFIME UI") return true;
            if (Area > FallbackArea) { FallbackArea = Area; Fallback = hWnd; }
            return true;
        }, IntPtr.Zero);
        return Best != IntPtr.Zero ? Best : Fallback;
    }

    public static long[] Place(uint pid, int x, int y, int w, int h) {
        IntPtr hWnd = FindMainWindow(pid);
        if (hWnd == IntPtr.Zero) return new long[0];
        // Force a normal (unmaximized) placement with SW_SHOWNOACTIVATE.
        WINDOWPLACEMENT Wp = new WINDOWPLACEMENT();
        Wp.length = Marshal.SizeOf(typeof(WINDOWPLACEMENT));
        if (GetWindowPlacement(hWnd, ref Wp)) {
            Wp.flags = 0;
            Wp.showCmd = 4; // SW_SHOWNOACTIVATE
            Wp.rcNormalPosition = new RECT { Left = x, Top = y, Right = x + w, Bottom = y + h };
            SetWindowPlacement(hWnd, ref Wp);
        }
        // SWP_NOZORDER | SWP_NOACTIVATE
        SetWindowPos(hWnd, IntPtr.Zero, x, y, w, h, 0x0004 | 0x0010);
        // SW_SHOWNOACTIVATE
        ShowWindow(hWnd, 4);
        SetWindowPos(hWnd, IntPtr.Zero, x, y, w, h, 0x0004 | 0x0010);
        RECT R;
        GetWindowRect(hWnd, out R);
        return new long[] { hWnd.ToInt64(), R.Left, R.Top, R.Right - R.Left, R.Bottom - R.Top };
    }
}
'@

# Make this process per-monitor DPI aware so the secondary work area is in
# physical pixels (DISPLAY2: (-1620,0) 1620x2808 on this 150%-scaled host).
try { [LandNoFocusLaunch]::SetProcessDpiAwarenessContext([IntPtr](-4)) | Out-Null } catch {}

$ExePath = [System.IO.Path]::GetFullPath($ExePath)
if (-not (Test-Path -LiteralPath $ExePath -PathType Leaf)) { throw "Executable not found: $ExePath" }
if ([string]::IsNullOrWhiteSpace($WorkingDirectory)) { $WorkingDirectory = Split-Path -Parent $ExePath }
if (-not (Test-Path -LiteralPath $WorkingDirectory -PathType Container)) { throw "Working directory not found: $WorkingDirectory" }

$screen = [System.Windows.Forms.Screen]::AllScreens | Where-Object { -not $_.Primary } | Select-Object -First 1
if (-not $screen) { throw 'No secondary monitor found.' }
$work = $screen.WorkingArea

$saved = @{}
if ($CdpPort -gt 0) { $saved['CdpPort'] = $env:CdpPort; $env:CdpPort = [string]$CdpPort }
foreach ($k in $Environment.Keys) {
    if (-not $saved.ContainsKey($k)) { $saved[$k] = [Environment]::GetEnvironmentVariable($k, 'Process') }
    [Environment]::SetEnvironmentVariable($k, [string]$Environment[$k], 'Process')
}

try {
    $procId = [LandNoFocusLaunch]::Launch($ExePath, $WorkingDirectory)
} finally {
    foreach ($k in $saved.Keys) {
        if ($null -eq $saved[$k]) { [Environment]::SetEnvironmentVariable($k, $null, 'Process') }
        else { [Environment]::SetEnvironmentVariable($k, [string]$saved[$k], 'Process') }
    }
}

$deadline = (Get-Date).AddSeconds($TimeoutSeconds)
$placed = $null
$settleUntil = $null
while ($true) {
    $now = Get-Date
    if ($null -eq $placed -and $now -ge $deadline) { break }
    if ($null -ne $placed -and $now -ge $settleUntil) { break }
    try { $p = Get-Process -Id $procId -ErrorAction Stop } catch { throw "Launched process $procId exited before showing a window." }
    $r = [LandNoFocusLaunch]::Place([uint32]$procId, $work.X, $work.Y, $work.Width, $work.Height)
    if ($r.Length -gt 0) {
        $placed = $r
        if ($null -eq $settleUntil) { $settleUntil = $now.AddSeconds($SettleSeconds) }
    }
    Start-Sleep -Milliseconds 250
}

if (-not $placed) { throw "Process $procId did not expose a top-level window within $TimeoutSeconds s." }
"PID=$procId HWND=$($placed[0]) monitor=$($screen.DeviceName) rect=($($placed[1]),$($placed[2])) size=$($placed[3])x$($placed[4])"
