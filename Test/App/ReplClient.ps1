<#
.SYNOPSIS
Sends one or many line-based requests to Mountain's in-process DebugREPL over
loopback TCP and prints the replies.

.DESCRIPTION
DebugREPL is Mountain's opt-in research-preview control plane. It is compiled
only with the `DebugREPL` Cargo feature and listens only when the app is
launched with `DebugREPL=1` (or `on`/`true`/`yes`). The listener binds
127.0.0.1 on `DebugREPLPort` (default 5051). Wire contract: one non-empty
request line produces exactly one reply line; blank lines produce no reply.
Replies start with `ok` on success and `refused:` on a declared refusal.
This script never launches, stops or signals Mountain and needs no CDP.

The port is `-Port` when given, else `LAND_REPL_PORT`, else 5051.

.PARAMETER Command
One or more request lines, e.g. `ping state`. With no commands, no
`-CommandFile` and no piped stdin, the script sends `ping` and `state`.

.PARAMETER CommandFile
Path to a UTF-8 text file with one request per line. Blank lines and lines
starting with `#` are skipped. Combined with `-Command` (commands first).

.PARAMETER Port
Loopback port. 0 (default) reads `LAND_REPL_PORT`, then falls back to 5051.

.PARAMETER TimeoutMs
Per-reply read timeout in milliseconds (default 5000). A slow form such as a
test-bridge run needs a larger value.

.PARAMETER Json
Print one JSON array of `{index, command, ok, reply}` objects instead of raw
reply lines.

.PARAMETER Quiet
Print nothing; use the exit code only.

.PARAMETER AllowRefused
Exit 0 even when a reply is `refused: ...` (exploration mode). By default a
refusal exits 3.

.OUTPUTS
Raw replies on stdout (or JSON with -Json). Diagnostics go to stderr.

.EXIT CODES
0  every reply started with `ok` (or `refused:` with -AllowRefused)
2  could not connect: nothing is listening on 127.0.0.1:<port>
3  at least one reply was a refusal or an error (not `ok`)
4  the connection timed out, closed early (EOF), or a reply was missing

.EXAMPLE
pwsh -NoProfile -File "Element/Mountain/Test/App/ReplClient.ps1" ping state

.EXAMPLE
# Probe the workbench for extension and icon state; show JSON, allow refusals.
pwsh -NoProfile -File "Element/Mountain/Test/App/ReplClient.ps1" -Json -AllowRefused extensions icons

.EXAMPLE
# Replay a request file against a non-default port.
pwsh -NoProfile -File "Element/Mountain/Test/App/ReplClient.ps1" -Port 5052 -CommandFile .\repl-requests.txt

.EXAMPLE
# Piped stdin works too (one request per line).
"ping`nstate" | pwsh -NoProfile -File "Element/Mountain/Test/App/ReplClient.ps1"
#>
[CmdletBinding()]
param(
	[Parameter(Position = 0, ValueFromRemainingArguments = $true)]
	[string[]] $Command,

	[string] $CommandFile,

	[int] $Port = 0,

	[int] $TimeoutMs = 5000,

	[switch] $Json,

	[switch] $Quiet,

	[switch] $AllowRefused
)

$ErrorActionPreference = 'Stop'

function Resolve-Port {
	param([int] $Requested)
	if ($Requested -gt 0) { return $Requested }
	if ($env:LAND_REPL_PORT) {
		$Parsed = 0
		if ([int]::TryParse($env:LAND_REPL_PORT.Trim(), [ref] $Parsed) -and $Parsed -gt 0 -and $Parsed -lt 65536) {
			return $Parsed
		}
	}
	return 5051
}

$TargetPort = Resolve-Port -Requested $Port

# ---- Collect requests -------------------------------------------------------
$Requests = New-Object System.Collections.Generic.List[string]

if ($Command) {
	foreach ($Each in $Command) { $Requests.Add($Each) }
}

if ($CommandFile) {
	if (-not (Test-Path -LiteralPath $CommandFile)) {
		[Console]::Error.WriteLine("repl-client: command file not found: $CommandFile")
		exit 2
	}
	foreach ($Line in [System.IO.File]::ReadAllLines((Resolve-Path -LiteralPath $CommandFile).Path)) {
		$Trimmed = $Line.Trim()
		if ($Trimmed -and -not $Trimmed.StartsWith('#')) { $Requests.Add($Trimmed) }
	}
}

if ($Requests.Count -eq 0 -and [Console]::IsInputRedirected) {
	while ($null -ne ($Line = [Console]::In.ReadLine())) {
		$Trimmed = $Line.Trim()
		if ($Trimmed -and -not $Trimmed.StartsWith('#')) { $Requests.Add($Trimmed) }
	}
}

if ($Requests.Count -eq 0) {
	$Requests.Add('ping')
	$Requests.Add('state')
}

# ---- Connect ----------------------------------------------------------------
$Client = New-Object System.Net.Sockets.TcpClient
try {
	$Connected = $Client.ConnectAsync('127.0.0.1', $TargetPort).Wait(2000)
} catch {
	$Connected = $false
}

if (-not $Connected -or -not $Client.Connected) {
	$Client.Close()
	[Console]::Error.WriteLine("repl-client: no DebugREPL listening on 127.0.0.1:$TargetPort. Launch a Mountain build compiled with the DebugREPL feature and DebugREPL=1 (optionally DebugREPLPort=<port>), then pass -Port or set LAND_REPL_PORT.")
	exit 2
}

$Encoding = New-Object System.Text.UTF8Encoding($false)
$Stream = $Client.GetStream()
$Stream.ReadTimeout = $TimeoutMs
$Stream.WriteTimeout = $TimeoutMs
$Reader = New-Object System.IO.StreamReader($Stream, $Encoding, $false, 4096, $true)
$Writer = New-Object System.IO.StreamWriter($Stream, $Encoding, 4096, $true)
$Writer.NewLine = "`n"
$Writer.AutoFlush = $true

$Results = New-Object System.Collections.Generic.List[object]
$ExitCode = 0

try {
	for ($Index = 0; $Index -lt $Requests.Count; $Index++) {
		$Request = $Requests[$Index]

		if (-not $Request.Trim()) { continue }

		try {
			$Writer.WriteLine($Request)
		} catch {
			[Console]::Error.WriteLine("repl-client: failed to send request #${Index}: $($_.Exception.Message)")
			$ExitCode = 4
			break
		}

		try {
			$Reply = $Reader.ReadLine()
		} catch {
			[Console]::Error.WriteLine("repl-client: timed out or failed waiting for a reply to request #${Index} ($Request) after ${TimeoutMs}ms: $($_.Exception.Message)")
			$ExitCode = 4
			break
		}

		if ($null -eq $Reply) {
			[Console]::Error.WriteLine("repl-client: DebugREPL closed the connection before replying to request #${Index} ($Request).")
			$ExitCode = 4
			break
		}

		$IsOk = ($Reply -eq 'ok') -or $Reply.StartsWith('ok ')

		$Results.Add([pscustomobject]@{
			index   = $Index
			command = $Request
			ok      = $IsOk
			reply   = $Reply
		})

		if (-not $IsOk -and -not $AllowRefused -and $ExitCode -eq 0) {
			$ExitCode = 3
		}

		if (-not $Quiet -and -not $Json) {
			Write-Output $Reply
		}
	}
} finally {
	$Writer.Dispose()
	$Reader.Dispose()
	$Stream.Dispose()
	$Client.Close()
}

if ($Json -and -not $Quiet) {
	# `.ToArray()` rather than `@($Results)`: wrapping a generic List in the
	# array subexpression makes ConvertTo-Json throw "Argument types do not
	# match" on PowerShell 7.
	ConvertTo-Json -InputObject $Results.ToArray() -Depth 4
}

exit $ExitCode
