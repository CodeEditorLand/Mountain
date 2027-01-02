<#
.SYNOPSIS
	Element/Mountain/Test/Run.ps1: Mountain-owned opt-in driver for the native
	Rust test programs declared in Element/Mountain/Cargo.toml.

.DESCRIPTION
	Mountain owns its Rust/app/runtime/IPC/Reactor/UI/DebugREPL test programs:
	the `[[test]]` targets under `Element/Mountain/Test/*.rs`. This driver is the
	owner-local script that invokes them; it does not declare a second manifest
	(it reads the target names from the generated typed Cargo table) and it never runs from a normal
	build, a package lifecycle hook or `cargo build`.

	Nothing runs unless this script is invoked explicitly with a target (or
	`-Lib`). With no target it only prints the available targets.

	Feature-gated targets keep their Cargo gates:
	  * `RPC_Dispatch` / `OpenTextDocument` require `--features Surface_Generated`.
	  * Reactor slices require `-Features ReactorBackend` (or a focused
	    `Reactor*` feature); Substrate reactor rounds live in `cargo test -p
	    Reactor`, not here.
	  * `ReplSmoke` live checks need a Mountain build with the `DebugREPL`
	    feature launched with `DebugREPL=1`; pass `-ReplPort <port>` to set
	    `LAND_REPL_PORT` and `LAND_REPL_REQUIRE=1` so skips become failures.
	  * `FirstLaunch` / `RouteSmoke` need a built package / Rest tree.

.PARAMETER Target
	One or more `[[test]]` target names (for example `ReplSmoke`,
	`FeatureGates`, `RouteSmoke`), or `all` for every declared target. With no
	target and no `-Lib`, the script lists the targets and exits 0.

.PARAMETER Lib
	Run the Mountain library unit tests (`cargo test -p Mountain --lib`)
	instead of an integration target. May be combined with `-Target`? No -
	`-Lib` runs only the library tests.

.PARAMETER Features
	Optional Cargo features passed to `cargo test` (`--features ...`), e.g.
	`ReactorBackend` or `Surface_Generated`. Omitted by default (Cargo default
	features only).

.PARAMETER ReplPort
	Optional DebugREPL loopback port for `ReplSmoke`. When greater than zero the
	script sets `LAND_REPL_PORT=<port>` and `LAND_REPL_REQUIRE=1` for the child
	process only, so a missing live REPL fails instead of skipping.

.PARAMETER List
	Print the declared `[[test]]` target names (read from the generated Cargo table) and exit.

.PARAMETER DryRun
	Print the `cargo test` command(s) that would run without executing them.

.EXAMPLE
	pwsh -NoProfile -File Element/Mountain/Test/Run.ps1 -List

.EXAMPLE
	pwsh -NoProfile -File Element/Mountain/Test/Run.ps1 -Target FeatureGates

.EXAMPLE
	pwsh -NoProfile -File Element/Mountain/Test/Run.ps1 -Target ReplSmoke -Features DebugREPL -ReplPort 5052

.NOTES
	Do not run while builds are paused or while another process holds
	`Target\debug\dev-build.lock`; this script refuses a held lock. Run the
	packaged-app smoke programs (Element/Mountain/Test/App/**) only after a
	package exists; they never build or launch the app themselves.
#>
[CmdletBinding()]
param(
	[string[]]$Target = @(),

	[switch]$Lib,

	[string]$Features = '',

	[int]$ReplPort = 0,

	[switch]$List,

	[switch]$DryRun
)

$ErrorActionPreference = 'Stop'

# `Element/Mountain/Test` -> Land root (three levels up).
$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..\..\..')).Path
$CargoTable = Join-Path $RepoRoot 'Element\Mountain\Test\FeatureGates\Support\CargoTable.rs'

if (-not (Test-Path -LiteralPath $CargoTable)) {
	throw "Mountain test driver: generated Cargo table not found at $CargoTable (run Maintain Derivation::CargoTable generation)"
}

# The single target list is the generated typed Cargo table's Mountain `Test`
# target rows (emitted by Maintain Derivation::CargoTable from Cargo metadata);
# this driver never parses Cargo.toml or keeps a second copy.
$Declared = [System.Collections.Generic.List[string]]::new()
$InMountain = $false
$InTargets = $false
foreach ($Line in Get-Content -LiteralPath $CargoTable) {
	if ($Line -match '^\tCrate \{$') {
		$InMountain = $false
		$InTargets = $false
		continue
	}
	if ($Line -match '^\t\tName:\s*"Mountain",$') {
		$InMountain = $true
		continue
	}
	if (-not $InMountain) {
		continue
	}
	if ($Line -match '^\t\tTargets:\s*&\[$') {
		$InTargets = $true
		continue
	}
	if ($Line -match '^\t\t\],$') {
		$InTargets = $false
		continue
	}
	if ($InTargets -and $Line -match '^\t\t\tTarget \{ Name: "([^"]+)", Kind: "Test", Path: "[^"]+" \},$') {
		$Declared.Add($Matches[1])
	}
}

if ($Declared.Count -eq 0) {
	throw "Mountain test driver: generated Cargo table $CargoTable declares no Mountain Test targets"
}

if ($List -or (-not $Lib -and $Target.Count -eq 0)) {
	Write-Host 'Mountain native test targets (generated Cargo table Mountain Test rows):'

	$Declared | ForEach-Object { Write-Host "  $_" }
	Write-Host ''
	Write-Host 'Run one or more explicitly: -Target <Name[,Name...]> | -Target all | -Lib'
	Write-Host 'Optional: -Features <cargo features>  -ReplPort <port> for ReplSmoke  -DryRun'
	return
}

$Selected = [System.Collections.Generic.List[string]]::new()
if ($Lib) {
	foreach ($Each in $Target) {
		Write-Warning "Mountain test driver: -Lib runs the library tests only; ignoring -Target $Each"
	}
} else {
	foreach ($Requested in $Target) {
		if ($Requested -eq 'all') {
			foreach ($Name in $Declared) {
				if (-not $Selected.Contains($Name)) {
					$Selected.Add($Name)
				}
			}
			continue
		}
		if ($Declared -notcontains $Requested) {
			throw "Mountain test driver: unknown target '$Requested'. Declared targets: $($Declared -join ', '). Use -List."
		}
		if (-not $Selected.Contains($Requested)) {
			$Selected.Add($Requested)
		}
	}
}

# Refuse while a dev-iterate build holds the exclusive build lock.
$Lock = Join-Path $RepoRoot 'Target\debug\dev-build.lock'
if (Test-Path -LiteralPath $Lock) {
	try {
		$Stream = [System.IO.File]::Open($Lock, 'Open', 'ReadWrite', 'None')
		$Stream.Close()
	} catch {
		throw "Mountain test driver refused: a build holds $Lock. Wait for the build to finish (do not run tests against a tree being rebuilt)."
	}
}

$CargoArgs = @('test', '-p', 'Mountain')
if (-not [string]::IsNullOrWhiteSpace($Features)) {
	$CargoArgs += @('--features', $Features)
}
if ($Lib) {
	$CargoArgs += '--lib'
} else {
	foreach ($Name in $Selected) {
		$CargoArgs += @('--test', $Name)
	}
}

if ($DryRun) {
	Write-Host "[dry-run] cwd: $RepoRoot"
	if ($ReplPort -gt 0) {
		Write-Host "[dry-run] env LAND_REPL_PORT=$ReplPort LAND_REPL_REQUIRE=1"
	}
	Write-Host "[dry-run] cargo $($CargoArgs -join ' ')"
	return
}

Push-Location $RepoRoot
$ExitCode = 1
$PreviousPort = $env:LAND_REPL_PORT
$PreviousRequire = $env:LAND_REPL_REQUIRE
try {
	if ($ReplPort -gt 0) {
		$env:LAND_REPL_PORT = "$ReplPort"
		$env:LAND_REPL_REQUIRE = '1'
	}

	Write-Host "[mountain-test] cargo $($CargoArgs -join ' ')"
	& cargo @CargoArgs
	$ExitCode = $LASTEXITCODE
} finally {
	if ($null -eq $PreviousPort) {
		Remove-Item Env:LAND_REPL_PORT -ErrorAction SilentlyContinue
	} else {
		$env:LAND_REPL_PORT = $PreviousPort
	}
	if ($null -eq $PreviousRequire) {
		Remove-Item Env:LAND_REPL_REQUIRE -ErrorAction SilentlyContinue
	} else {
		$env:LAND_REPL_REQUIRE = $PreviousRequire
	}
	Pop-Location
}

exit $ExitCode
