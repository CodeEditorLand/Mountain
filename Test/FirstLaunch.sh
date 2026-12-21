#!/usr/bin/env bash
# First-launch smoke for the packaged Mountain.app.
#
# Usage: bash Test/FirstLaunch.sh [APP_OR_BINARY] [SECONDS]
#
# Launches the app binary (default: Land/Target/debug/bundle/macos/Mountain.app,
# then Element/Mountain/Target/debug/bundle/macos/Mountain.app) with the app's
# default environment, waits up to SECONDS (default 12) for the process to
# settle, then asserts:
#   - the process is still alive;
#   - the log has no `asset not found`, `panicked`, `web content process
#     terminated` or `[ERROR]` lines;
#   - for Tauri routes the localhost listener line (`tiny_http ... listening`)
#     or no error output is present.
# Exits 0 on pass, 1 on fail; prints the log tail on failure.

set -u

Root="$(cd "$(dirname "$0")/.." && pwd)"

Candidate="${1:-}"

Wait="${2:-12}"

if [ -z "$Candidate" ]; then
	if [ -d "$Root/../../Target/debug/bundle/macos/Mountain.app" ]; then
		Candidate="$Root/../../Target/debug/bundle/macos/Mountain.app"
	elif [ -d "$Root/Target/debug/bundle/macos/Mountain.app" ]; then
		Candidate="$Root/Target/debug/bundle/macos/Mountain.app"
	else
		echo "[FirstLaunch] FAIL: no Mountain.app bundle found (pass the app path)"

		exit 1
	fi
fi

if [ -d "$Candidate" ]; then
	Binary="$Candidate/Contents/MacOS/Mountain"
else
	Binary="$Candidate"
fi

if [ ! -x "$Binary" ]; then
	echo "[FirstLaunch] FAIL: binary not executable: $Binary"

	exit 1
fi

Log="${TMPDIR:-/tmp}/mountain-firstlaunch-$$.log"

env -u LandRoute -u LandProfile "$Binary" > "$Log" 2>&1 &
Pid=$!

cleanup() {
	kill "$Pid" 2>/dev/null

	sleep 1

	kill -9 "$Pid" 2>/dev/null
}

trap cleanup EXIT

Elapsed=0

while [ "$Elapsed" -lt "$Wait" ]; do
	sleep 1

	Elapsed=$((Elapsed + 1))

	if ! kill -0 "$Pid" 2>/dev/null; then
		break
	fi

	if grep -q "tiny_http" "$Log" 2>/dev/null && [ "$Elapsed" -ge 3 ]; then
		break
	fi
done

Alive=0

kill -0 "$Pid" 2>/dev/null && Alive=1

cleanup

trap - EXIT

Failures=0

if [ "$Alive" -ne 1 ]; then
	echo "[FirstLaunch] FAIL: process exited before ${Wait}s (elapsed ${Elapsed}s)"

	Failures=$((Failures + 1))
fi

for Pattern in "asset not found" "panicked" "web content process terminated" "\[ERROR\]"; do
	if grep -q "$Pattern" "$Log" 2>/dev/null; then
		echo "[FirstLaunch] FAIL: log contains '$Pattern'"

		Failures=$((Failures + 1))
	fi
done

if [ ! -s "$Log" ]; then
	echo "[FirstLaunch] FAIL: empty launch log (no boot output)"

	Failures=$((Failures + 1))
fi

if [ "$Failures" -ne 0 ]; then
	echo "[FirstLaunch] --- log ($Log) ---"

	cat "$Log"

	echo "[FirstLaunch] --- end log ---"

	exit 1
fi

echo "[FirstLaunch] OK: $Binary stayed alive ${Elapsed}s with clean log ($Log)"

exit 0
