/**
 * # Mountain/Test/App/FunctionalSmoke/Dialog/Script.mjs: Temporary PowerShell native dialog helper script.
 *
 * @module Test/App/FunctionalSmoke/Dialog/Script
 */

export default String.raw`param(
    [Parameter(Mandatory=$true)][int]$ProcessID,
    [string]$Title = '',
    [ValidateSet('list','click','close')][string]$Action = 'list',
    [int]$ButtonID = 1
)
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @"
using System;
using System.Text;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public static class LandSmokeDialog {
    public delegate bool EnumProc(IntPtr hWnd, IntPtr lParam);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr lParam);
    [DllImport("user32.dll")] public static extern bool EnumChildWindows(IntPtr parent, EnumProc cb, IntPtr lParam);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint pid);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetClassName(IntPtr hWnd, StringBuilder sb, int max);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetWindowText(IntPtr hWnd, StringBuilder sb, int max);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern int GetDlgCtrlID(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr hWnd, uint msg, IntPtr wParam, IntPtr lParam);
    public static string Text(IntPtr h) { var sb = new StringBuilder(1024); GetWindowText(h, sb, sb.Capacity); return sb.ToString(); }
    public static string Cls(IntPtr h) { var sb = new StringBuilder(256); GetClassName(h, sb, sb.Capacity); return sb.ToString(); }
    public static List<IntPtr> TopLevel(uint pid) {
        var list = new List<IntPtr>();
        EnumWindows((h, l) => { uint p; GetWindowThreadProcessId(h, out p); if (p == pid && IsWindowVisible(h)) list.Add(h); return true; }, IntPtr.Zero);
        return list;
    }
    public static List<IntPtr> Children(IntPtr parent) {
        var list = new List<IntPtr>();
        EnumChildWindows(parent, (h, l) => { list.Add(h); return true; }, IntPtr.Zero);
        return list;
    }
}
"@
$dialogs = @()
foreach ($h in [LandSmokeDialog]::TopLevel([uint32]$ProcessID)) {
    $cls = [LandSmokeDialog]::Cls($h)
    $txt = [LandSmokeDialog]::Text($h)
    if ($cls -eq '#32770' -and ($Title -eq '' -or $txt -eq $Title -or $txt -like "*$Title*")) {
        $buttons = @()
        foreach ($c in [LandSmokeDialog]::Children($h)) {
            if ([LandSmokeDialog]::Cls($c) -eq 'Button') {
                $buttons += [pscustomobject]@{ hwnd = $c.ToInt64(); id = [LandSmokeDialog]::GetDlgCtrlID($c); text = [LandSmokeDialog]::Text($c) }
            }
        }
        $dialogs += [pscustomobject]@{ hwnd = $h.ToInt64(); cls = $cls; title = $txt; buttons = $buttons }
    }
}
if ($Action -eq 'list') { $dialogs | ConvertTo-Json -Depth 5 -Compress; exit 0 }
if ($dialogs.Count -eq 0) { [pscustomobject]@{ clicked = $false; closed = $false; reason = 'no matching dialog' } | ConvertTo-Json -Compress; exit 1 }
$d = $dialogs[0]
if ($Action -eq 'close') {
    $ok = [LandSmokeDialog]::PostMessage([IntPtr]$d.hwnd, 0x0010, [IntPtr]::Zero, [IntPtr]::Zero)
    [pscustomobject]@{ closed = [bool]$ok; dialog = $d.title; hwnd = $d.hwnd; method = 'WM_CLOSE' } | ConvertTo-Json -Compress
    exit 0
}
$btn = $d.buttons | Where-Object { $_.text -match '^(OK|&OK|Yes|&Yes)$' } | Select-Object -First 1
if (-not $btn) { $btn = $d.buttons | Where-Object { $_.id -eq $ButtonID } | Select-Object -First 1 }
if (-not $btn) { [pscustomobject]@{ clicked = $false; closed = $false; reason = 'no matching button'; buttons = $d.buttons } | ConvertTo-Json -Depth 5 -Compress; exit 1 }
$posted = [LandSmokeDialog]::PostMessage([IntPtr]$btn.hwnd, 0x00F5, [IntPtr]::Zero, [IntPtr]::Zero)
[pscustomobject]@{ clicked = [bool]$posted; dialog = $d.title; hwnd = $d.hwnd; button = $btn.text; buttonID = $btn.id; buttonHwnd = $btn.hwnd; method = 'BM_CLICK' } | ConvertTo-Json -Compress
`;
