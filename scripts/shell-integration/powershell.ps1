# CodeEditorLand shell integration for PowerShell.
# Injected via `-NoExit -Command . "<script>"` when LAND_SHELL_INTEGRATION=1.
# Emits OSC 633 prompt/cwd/env sequences so the terminal service can track
# integration activation and verify environment reports with VSCODE_NONCE.

if ($env:LAND_SHELL_INTEGRATION_ACTIVE) {
    return
}
$env:LAND_SHELL_INTEGRATION_ACTIVE = '1'

$Global:__LandNonce = $env:VSCODE_NONCE
$env:VSCODE_NONCE = $null

function __Land-Osc([string]$Sequence) {
    [Console]::Write([char]27 + ']633;' + $Sequence + [char]7)
}

function __Land-Escape([string]$Value) {
    if ($null -eq $Value) {
        return ''
    }
    return $Value.Replace('\', '\\').Replace(';', '\x3b').Replace("`n", '\x0a').Replace("`r", '\x0d')
}

function prompt {
    $Cwd = (Get-Location).Path
    __Land-Osc 'A'
    __Land-Osc ('P;cwd=' + $Cwd)
    if ($Global:__LandNonce) {
        __Land-Osc ('EnvSingleStart;1;' + $Global:__LandNonce)
        __Land-Osc ('EnvSingleEntry;PATH;' + (__Land-Escape $env:PATH) + ';' + $Global:__LandNonce)
        __Land-Osc ('EnvSingleEntry;HOME;' + (__Land-Escape $env:USERPROFILE) + ';' + $Global:__LandNonce)
        __Land-Osc ('EnvSingleEntry;PWD;' + (__Land-Escape $Cwd) + ';' + $Global:__LandNonce)
        __Land-Osc ('EnvSingleEnd;' + $Global:__LandNonce)
    }
    __Land-Osc 'B'
    return "PS $Cwd> "
}

$env:VSCODE_SHELL_INTEGRATION = '1'
