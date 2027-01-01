# CodeEditorLand shell integration for PowerShell.
# Ported from VS Code's shellIntegration.ps1 (OSC 633 A/B/C/D/E/P/EnvSingle);
# injected via `-NoExit -Command . "<script>"` when LAND_SHELL_INTEGRATION=1.
# Emits prompt/cwd/env and command execution sequences with the host nonce
# (VSCODE_NONCE) so the workbench's shell integration addon trusts them.

# Prevent installing more than once per session.
if ((Test-Path variable:global:__LandState) -and $null -ne $Global:__LandState.OriginalPrompt) {
    return
}

# Disable shell integration when the language mode is restricted.
if ($ExecutionContext.SessionState.LanguageMode -ne 'FullLanguage') {
    return
}

if ($env:LAND_SHELL_INTEGRATION_ACTIVE) {
    return
}
$env:LAND_SHELL_INTEGRATION_ACTIVE = '1'

$Global:__LandState = @{
    OriginalPrompt = $function:prompt
    LastHistoryId = -1
    IsInExecution = $false
    HasPSReadLine = $false
}

# Store the nonce in a regular variable and unset the environment variable.
$Global:__LandNonce = $env:VSCODE_NONCE
$env:VSCODE_NONCE = $null

function Global:__Land-Escape([string]$Value) {
    # Escape backslash, semicolon and control characters as \ and \xAB,
    # the encoding VS Code's shell integration addon deserializes.
    [regex]::Replace($Value, "[$([char]0x00)-$([char]0x1f)\\\n;]", { param($Match)
        -Join (
            [System.Text.Encoding]::UTF8.GetBytes($Match.Value) | ForEach-Object { '\x{0:x2}' -f $_ }
        )
    })
}

function Global:prompt {
    $FakeCode = [int]!$global:?
    Set-StrictMode -Off
    $LastHistoryEntry = Get-History -Count 1
    $Result = ''
    # Finish the previous command when one executed since the last prompt.
    if ($Global:__LandState.LastHistoryId -ne -1 -and ($Global:__LandState.HasPSReadLine -eq $false -or $Global:__LandState.IsInExecution -eq $true)) {
        $Global:__LandState.IsInExecution = $false
        if ($LastHistoryEntry.Id -eq $Global:__LandState.LastHistoryId) {
            $Result += "$([char]0x1b)]633;D`a"
        }
        else {
            $Result += "$([char]0x1b)]633;D;$FakeCode`a"
        }
    }
    # Prompt started (OSC 633 ; A).
    $Result += "$([char]0x1b)]633;A`a"
    # CWD property with the host nonce (OSC 633 ; P ; Cwd=<value> ; <nonce>).
    $CWD = (Get-Location).ProviderPath
    if ($CWD) {
        $Result += "$([char]0x1b)]633;P;Cwd=$(__Land-Escape $CWD);$($Global:__LandNonce)`a"
    }
    # Environment report with the host nonce (OSC 633 ; EnvSingle*).
    if ($Global:__LandNonce) {
        $Result += "$([char]0x1b)]633;EnvSingleStart;1;$($Global:__LandNonce)`a"
        $Result += "$([char]0x1b)]633;EnvSingleEntry;PATH;$(__Land-Escape $env:PATH);$($Global:__LandNonce)`a"
        $Result += "$([char]0x1b)]633;EnvSingleEntry;HOME;$(__Land-Escape $env:USERPROFILE);$($Global:__LandNonce)`a"
        $Result += "$([char]0x1b)]633;EnvSingleEntry;PWD;$(__Land-Escape $CWD);$($Global:__LandNonce)`a"
        $Result += "$([char]0x1b)]633;EnvSingleEnd;$($Global:__LandNonce)`a"
    }
    # Restore $? before running the original prompt.
    if ($FakeCode -ne 0) {
        Write-Error 'failure' -ea ignore
    }
    $Result += $Global:__LandState.OriginalPrompt.Invoke()
    # Prompt end (OSC 633 ; B).
    $Result += "$([char]0x1b)]633;B`a"
    $Global:__LandState.LastHistoryId = $LastHistoryEntry.Id
    return $Result
}

# Report whether the shell is a Windows backend (conpty).
if ($PSVersionTable.PSVersion -lt '6.0') {
    [Console]::Write("$([char]0x1b)]633;P;IsWindows=$true`a")
}
else {
    [Console]::Write("$([char]0x1b)]633;P;IsWindows=$IsWindows`a")
}

# Rich command detection: explicit command line (E) + command executed (C)
# right before execution when PSReadLine is available, matching VS Code.
if (Get-Module -Name PSReadLine) {
    $Global:__LandState.HasPSReadLine = $true
    [Console]::Write("$([char]0x1b)]633;P;HasRichCommandDetection=True`a")
    $Global:__LandState.OriginalPSConsoleHostReadLine = $function:PSConsoleHostReadLine
    function Global:PSConsoleHostReadLine {
        $CommandLine = $Global:__LandState.OriginalPSConsoleHostReadLine.Invoke()
        $Global:__LandState.IsInExecution = $true
        $Result = "$([char]0x1b)]633;E;$(__Land-Escape $CommandLine);$($Global:__LandNonce)`a"
        $Result += "$([char]0x1b)]633;C`a"
        $Host.UI.Write($Result)
        $CommandLine
    }
}

$env:VSCODE_SHELL_INTEGRATION = '1'
