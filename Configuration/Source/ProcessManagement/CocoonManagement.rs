//! # Mountain::ProcessManagement::CocoonManagement: Cocoon sidecar lifecycle
//!
//! ## Contract
//!
//! - Declares the 21 child modules for build environment, state, gRPC connect,
//!   activation events, hard kill, launch, health monitoring, bootstrap
//!   resolution, panel restore, seeding, handshake, restart handler, startup
//!   activation, stale sweep, IO forwarders and pattern matching.
//! - Owns the port constants (`CocoonGRPCPort` default 50052,
//!   `MountainGRPCPort` default 50051), WebSocket port/secret cells, backoff
//!   parameters (200 ms initial, 2 s ceiling, 30 s budget), handshake and
//!   health constants, and the global `CocoonState`/`CocoonHealth`/`CocoonPID`.
//! - `InitializeCocoon(<ApplicationHandle>, <Environment>) -> Result<(),
//!   Error_Common::Enum>`: skips spawning on `Spawn=0|false` or a gated-off
//!   build, otherwise launches the sidecar.
//! - `HardKillCocoon()`: force-terminates the stored child after shutdown.
//! - `GetCocoonPID() -> Option<u32>`, `Record_Exit(<Code>, <Signal>)` and
//!   `Last_Exit() -> Option<(Option<i32>, Option<String>)>`: read the mirrored
//!   PID and record or read the last child exit.
//! - `WSPort() -> u16` and `WSSecretHex() -> String`: read the one-time
//!   WebSocket port and secret, returning `0`/empty before initialization.
//! - Refuses `Spawn=0|false` or feature-gated builds by logging and returning
//!   `Ok(())` (mechanism: `match`/`cfg`); launch failures propagate as
//!   `FileSystemNotFound` or `IPCError`.
//!
//! ## Limits
//!
//! - Does not guarantee the child is healthy after launch; the health monitor
//!   owns crash detection.
//! - `MaxRestartAttempts` and `RestartWindowSeconds` are declared but not read
//!   by the health monitor.
//! - `GetCocoonPID` does not prove the process is alive; it only reads the last
//!   stored PID.

use std::sync::{Arc, OnceLock};

use once_cell::sync::Lazy;
use Common::Error::Common as Error_Common;
use tauri::AppHandle;
use tokio::sync::Mutex;

use crate::{
	Environment::MountainEnvironment::MountainEnvironment,
	IPC::Common::HealthStatus::HealthMonitor::Struct as HealthMonitor,
	dev_log,
};

/// Builds the Cocoon subprocess environment map.
pub mod BuildCocoonEnvironment;

/// Mutable lifecycle state for the Cocoon child process.
pub mod CocoonProcessState;

/// Dials Cocoon's gRPC server with exponential backoff and child-exit
/// detection.
pub mod ConnectToCocoongRPC;

/// Finds `workspaceContains:` patterns matched by at least one workspace
/// folder.
pub mod FindMatchingWorkSpaceContainsPatterns;

/// Fires supplementary root-config `workspaceContains:` activation events.
pub mod FireRootConfigActivationEvents;

/// Fires `workspaceContains:` activation events from scanned extension
/// manifests.
pub mod FireWorkSpaceContainsEvents;

/// Force-terminates the stored Cocoon child after graceful shutdown.
pub mod HardKillCocoon;

/// Launches and wires the Cocoon sidecar process.
pub mod LaunchAndManageCocoonSideCar;

/// Monitors Cocoon health and schedules restarts with backoff.
pub mod MonitorCocoonHealthTask;

/// Matches a `workspaceContains:` pattern against relative entries.
pub mod PatternMatchesAnyEntry;

/// Resolves the compiled Cocoon entry script path.
pub mod ResolveBootstrapScript;

/// Restores persisted webview panels after reload.
pub mod RestoreWebviewPanels;

/// Seeds Cocoon with already-open documents.
pub mod SeedOpenDocuments;

/// Seeds Cocoon with already-open terminals.
pub mod SeedOpenTerminals;

/// Matches path segments against a `workspaceContains:` pattern.
pub mod SegmentMatch;

/// Sends `InitializeExtensionHost` and validates the handshake.
pub mod SendInitializationHandshake;

/// Matches one path segment against a glob fragment.
pub mod SingleSegmentMatch;

/// Spawns stdout/stderr forwarding tasks for Cocoon.
pub mod SpawnCocoonIOForwarders;

/// Wires the health-monitor restart channel to respawn Cocoon.
pub mod SpawnRestartHandler;

/// Starts post-connect workspace activation tasks.
pub mod SpawnStartupActivationTask;

/// Sweeps stale Cocoon processes holding the gRPC port.
pub mod SweepStaleCocoon;

/// Sidecar identifier used for Vine RPC calls to the Cocoon extension host.
const CocoonSideCarIdentifier:&str = "cocoon-main";

/// Parses a prewarmed `Network*Port` string into a `u16` at compile time,
/// falling back to `Default` when absent, empty, non-numeric or above
/// `u16::MAX`.
const fn Port(Value:Option<&str>, Default:u16) -> u16 {
	let Text = M!(Take_Some_Or(Value, Text, return Default));

	let Bytes = Text.as_bytes();

	if Bytes.is_empty() {
		return Default;
	}

	let mut Total:u32 = 0;

	let mut Index = 0;

	while Index < Bytes.len() {
		let Byte = Bytes[Index];

		if Byte < b'0' || Byte > b'9' {
			return Default;
		}

		Total = Total * 10 + (Byte - b'0') as u32;

		if Total > u16::MAX as u32 {
			return Default;
		}

		Index += 1;
	}

	Total as u16
}

/// The Cocoon gRPC port; `NetworkCocoonPort` overrides the 50052 default at
/// compile time so parallel sessions can pick distinct ports without editing
/// code.
const CocoonGRPCPort:u16 = Port(option_env!("NetworkCocoonPort"), 50052);

/// Per-spawn WebSocket port cell, filled once by `InitializeWsConfig`.
static CocoonWSPortCell:OnceLock<u16> = OnceLock::new();

/// Per-spawn WebSocket shared-secret cell, filled once by `InitializeWsConfig`.
static CocoonWSSecretCell:OnceLock<String> = OnceLock::new();

/// Picks an unused WebSocket port and generates a 32-byte hex secret once for
/// this process; later calls leave both cells unchanged.
fn InitializeWsConfig() {
	CocoonWSPortCell
		.get_or_init(|| portpicker::pick_unused_port().unwrap_or(0));

	CocoonWSSecretCell.get_or_init(|| {
		// Generate 32 random bytes as hex string.
		use std::fmt::Write;

		let Bytes:[u8; 32] = rand::random();

		Bytes.iter().fold(String::new(), |mut S, B| {
			write!(S, "{:02x}", B).ok();

			S
		})
	});
}

/// Returns the selected Cocoon WebSocket port, or `0` before
/// `InitializeWsConfig` runs.
pub fn WSPort() -> u16 { *CocoonWSPortCell.get().unwrap_or(&0) }

/// Returns the Cocoon WebSocket shared secret as a lowercase hex string, or
/// empty before `InitializeWsConfig` runs.
pub fn WSSecretHex() -> String {
	M!(CocoonWSSecretCell.get().cloned() |> Default)
}

/// The Mountain gRPC port; `NetworkMountainPort` overrides the 50051 default
/// at compile time.
const MountainGRPCPort:u16 = Port(option_env!("NetworkMountainPort"), 50051);

/// Initial delay in milliseconds for the Mountain -> Cocoon gRPC handshake
/// retry loop.
const GRPCConnectInitialMilliseconds:u64 = 200;

/// Maximum delay in milliseconds between gRPC handshake retry attempts.
const GRPCConnectMaxDelayMilliseconds:u64 = 2_000;

/// Total budget in milliseconds for the Mountain -> Cocoon gRPC handshake
/// retry loop.
const GRPCConnectBudgetMilliseconds:u64 = 30_000;

/// Relative path from the resolved Cocoon package root to the bundled entry
/// module; `ResolveBootstrapScript` uses it as a resource probe.
const CocoonBundleProbe:&str =
	"../Cocoon/Target/Bootstrap/Implementation/Cocoon/Main.js";

/// Timeout in milliseconds for the `InitializeExtensionHost` handshake
/// request.
const HandshakeTimeoutMilliseconds:u64 = 60000;

/// Interval in seconds between Cocoon health checks.
const HealthCheckIntervalSeconds:u64 = 5;

/// Declared restart-attempt ceiling; currently not read by the health monitor.
const MaxRestartAttempts:u32 = 3;

/// Declared restart window in seconds; currently not read by the health
/// monitor.
const RestartWindowSeconds:u64 = 300;

/// Shared Cocoon process lifecycle state behind a Tokio mutex.
static CocoonState:Lazy<Arc<Mutex<CocoonProcessState::CocoonProcessState>>> =
	Lazy::new(|| {
		Arc::new(Mutex::new(CocoonProcessState::CocoonProcessState::default()))
	});

/// Shared Cocoon health monitor state behind a Tokio mutex.
static CocoonHealth:Lazy<Arc<Mutex<HealthMonitor>>> =
	Lazy::new(|| Arc::new(Mutex::new(HealthMonitor::new())));

/// Last-known PID of the Cocoon child process. Mirrored here so callers can
/// read it without taking the async `CocoonState` mutex (e.g. from IPC
/// handlers such as `extensionHostStarter:start`). Set after spawn and cleared
/// by the health monitor when the child exits. `0` means "not running".
static CocoonPID:std::sync::atomic::AtomicU32 =
	std::sync::atomic::AtomicU32::new(0);

/// Return the Cocoon child process's OS PID, or `None` if Cocoon has not
/// been spawned (or has exited).
pub fn GetCocoonPID() -> Option<u32> {
	match CocoonPID.load(std::sync::atomic::Ordering::Relaxed) {
		0 => None,

		PID => Some(PID),
	}
}

/// The last observed exit of the Cocoon child: `(code, signal)`.
static LastExit:std::sync::Mutex<Option<(Option<i32>, Option<String>)>> =
	std::sync::Mutex::new(None);

/// Record the child's exit so `extensionHostStarter:getExitInfo` can report
/// the real code instead of the stub shape.
pub fn Record_Exit(Code:Option<i32>, Signal:Option<String>) {
	let mut Guard = match LastExit.lock() {
		Ok(Guard) => Guard,

		Err(Poisoned) => Poisoned.into_inner(),
	};

	*Guard = Some((Code, Signal));
}

/// The last recorded exit, when the child has exited at least once.
pub fn Last_Exit() -> Option<(Option<i32>, Option<String>)> {
	let Guard = match LastExit.lock() {
		Ok(Guard) => Guard,

		Err(Poisoned) => Poisoned.into_inner(),
	};

	Guard.clone()
}

/// Initializes the Cocoon sidecar manager unless spawning is disabled.
///
/// Skips with `Ok(())` when `Spawn` is `0` or `false`, and when the
/// `ExtensionHostCocoon` feature is off or `no_node_host` is set; otherwise
/// delegates to `LaunchAndManageCocoonSideCar::Fn`.
///
/// # Errors
///
/// Propagates `FileSystemNotFound` when the Cocoon bundle is missing and
/// `IPCError` when spawning or handshaking fails.
pub async fn InitializeCocoon(
	ApplicationHandle:&AppHandle,

	Environment:&Arc<MountainEnvironment>,
) -> Result<(), Error_Common::Enum> {
	dev_log!(
		"cocoon",
		"[CocoonManagement] Initializing Cocoon sidecar manager..."
	);

	// Skipping spawn (`Spawn=false` profiles) leaves extension-related IPC
	// returning the empty-state envelope; the workbench loads with no
	// extension activation.
	if matches!(std::env::var("Spawn").as_deref(), Ok("0") | Ok("false")) {
		dev_log!("cocoon", "[CocoonManagement] Skipping spawn (Spawn=false)");

		return Ok(());
	}

	#[cfg(all(feature = "ExtensionHostCocoon", not(no_node_host)))]
	{
		LaunchAndManageCocoonSideCar::Fn(
			ApplicationHandle.clone(),
			Environment.clone(),
		)
		.await
	}

	#[cfg(any(not(feature = "ExtensionHostCocoon"), no_node_host))]
	{
		dev_log!(
			"cocoon",
			"[CocoonManagement] Cocoon spawn gated off \
			 (feature=ExtensionHostCocoon disabled or \
			 TierExtensionHost=WebWorker)."
		);

		Ok(())
	}
}

/// Post-shutdown hard-kill: called after the `$shutdown` gRPC notification has
/// been sent (and either succeeded or timed out). Grabs the stored `Child`
/// handle and force-terminates it if still alive, then clears the handle and
/// sets `IsRunning = false`. Safe to call with no stored child (no-op).
pub async fn HardKillCocoon() { self::HardKillCocoon::Fn().await }
