#!/usr/bin/env bash
# Mountain gate chain: every Rust gate target plus the minimal-feature build.
#
# Runs from the Land workspace root (three levels above this script) so the
# cargo workspace resolves; set LAND_WORKSPACE to override. Prints one receipt
# line per gate and exits non-zero on the first failing gate.
set -euo pipefail

Here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
Workspace="${LAND_WORKSPACE:-$(cd "$Here/../../.." && pwd)}"

cd "$Workspace"

echo "[Gate] Workspace: $Workspace"

cargo test -p Mountain --offline --no-fail-fast \
	--test Assembly \
	--test Boundary \
	--test ChannelServer \
	--test Discard \
	--test Grove \
	--test OpenTextDocument \
	--test ProviderLookup \
	--test RPC_Dispatch \
	--test RPC_Route_Gate \
	--test Route \
	--test RouteGenerated \
	--test RouteSmoke \
	--test TileCohort

echo "[Gate] Default-feature gate targets: EXIT=0"

cargo check -p Mountain --no-default-features --features MistNative --offline

echo "[Gate] Minimal build (--no-default-features --features MistNative): EXIT=0"
echo "[Gate] All Mountain gates passed."
