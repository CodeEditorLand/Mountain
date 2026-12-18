//! # Mountain::ProcessManagement::CocoonManagement: Cocoon sidecar lifecycle
//!
//! ## What this is
//!
//! Lifecycle management for the Cocoon extension-host sidecar: declares 21
//! child modules (build environment, state, gRPC connect, activation events,
//! hard kill, launch, health monitor, bootstrap script, panel restore, seeding,
//! handshake, restart handler, startup activation, stale sweep, IO forwarders,
//! pattern matching); holds the port constants (`NetworkCocoonPort` 50052,
//! `NetworkMountainPort` 50051), WebSocket port/secret cells, backoff
//! parameters (200 ms → 2 s, 30 s budget), handshake/health constants and the
//! global `CocoonState`/`CocoonHealth`/`CocoonPID`; `InitializeCocoon` skips on
//! `Spawn=0|false` or a disabled feature and otherwise launches the sidecar;
//! `HardKillCocoon` force-terminates it after shutdown.
//!
//! ## What it refuses
//!
//! - `Spawn=0|false` or feature-gated builds: logs and returns `Ok(())`; launch
//!   failures propagate as `FileSystemNotFound`/`IPCError`.

use std::sync::{Arc, OnceLock};

use once_cell::sync::Lazy;
use ::Common::Error::Common;
use tauri::AppHandle;
use tokio::sync::Mutex;

use crate::{
	Environment::MountainEnvironment::MountainEnvironment,
	IPC::Common::HealthStatus::HealthMonitor::Struct as HealthMonitor,
	dev_log,
};

/// Buildcocoonenvironment module.
pub mod BuildCocoonEnvironment;

/// Cocoonprocessstate module.
pub mod CocoonProcessState;

/// ConnectToCocoongRPC module.
pub mod ConnectToCocoongRPC;

/// Findmatchingworkspacecontainspatterns module.
pub mod FindMatchingWorkSpaceContainsPatterns;

/// Firerootconfigactivationevents module.
pub mod FireRootConfigActivationEvents;

/// Fireworkspacecontainsevents module.
pub mod FireWorkSpaceContainsEvents;

/// Hardkillcocoon module.
pub mod HardKillCocoon;

/// Launchandmanagecocoonsidecar module.
pub mod LaunchAndManageCocoonSideCar;

/// Monitorcocoonhealthtask module.
pub mod MonitorCocoonHealthTask;

/// Patternmatchesanyentry module.
pub mod PatternMatchesAnyEntry;

/// Resolvebootstrapscript module.
pub mod ResolveBootstrapScript;

/// Restorewebviewpanels module.
pub mod RestoreWebviewPanels;

/// Seedopendocuments module.
pub mod SeedOpenDocuments;

/// Seedopenterminals module.
pub mod SeedOpenTerminals;

/// Segmentmatch module.
pub mod SegmentMatch;

/// Sendinitializationhandshake module.
pub mod SendInitializationHandshake;

/// Singlesegmentmatch module.
pub mod SingleSegmentMatch;

/// Spawncocoonioforwarders module.
pub mod SpawnCocoonIOForwarders;

/// Spawnrestarthandler module.
pub mod SpawnRestartHandler;

/// Spawnstartupactivationtask module.
pub mod SpawnStartupActivationTask;

/// Sweepstalecocoon module.
pub mod SweepStaleCocoon;

/// Configuration constants for Cocoon process management
const CocoonSideCarIdentifier:&str = "cocoon-main";

/// Parse a prewarmed `Network*Port` value at compile time, falling back to the
/// default when the value is absent or not a `u16`.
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

/// The Cocoon gRPC port, overridden by `NetworkCocoonPort` from `.env.Land*`
/// (prewarmed by `Build.rs` as `cargo:rustc-env`), so parallel sessions can
/// pick distinct ports without editing code.
const CocoonGRPCPort:u16 = Port(option_env!("NetworkCocoonPort"), 50052);

// ============================================================================
// B7-S6: Per-spawn WebSocket configuration for Sky<->Cocoon direct transport.
// ============================================================================

static CocoonWSPortCell:OnceLock<u16> = OnceLock::new();

static CocoonWSSecretCell:OnceLock<String> = OnceLock::new();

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

/// Wss port.
pub fn WSPort() -> u16 { *CocoonWSPortCell.get().unwrap_or(&0) }

/// Wss secret hex.
pub fn WSSecretHex() -> String {
	M!(CocoonWSSecretCell.get().cloned() |> Default)
}

/// The Mountain gRPC port, overridden by `NetworkMountainPort` from
/// `.env.Land*` (prewarmed by `Build.rs` as `cargo:rustc-env`).
const MountainGRPCPort:u16 = Port(option_env!("NetworkMountainPort"), 50051);

const BootstrapScriptPath:&str = "scripts/cocoon/bootstrap-fork.js";

/// Exponential-backoff retry parameters for the Mountain → Cocoon gRPC
/// handshake. After the Bootstrap.ts stage-reorder fix, Cocoon's RPCServer
/// (port 50052) starts as Stage 3 (before MountainConnection), so the port
/// is available within 2-5 seconds of spawn. Budget raised to 30 s as a
/// defensive buffer for slow hardware or contended startup.
/// Policy: start at 200 ms (matching real Cocoon bind times of
/// 150-600 ms), double each attempt up to a 2 s ceiling,
/// with a hard 30 s total-budget. Under healthy spawn timing (Cocoon
/// binds 50052 within 2-3s) this converges on attempts 5-8 in <~3s total;
/// under a genuinely dead Cocoon the loop abandons at the budget.
const GRPCConnectInitialMilliseconds:u64 = 200;

const GRPCConnectMaxDelayMilliseconds:u64 = 2_000;

const GRPCConnectBudgetMilliseconds:u64 = 30_000;

/// Relative path from the resolved Cocoon package root to the bundled
/// entry module. Used by the pre-flight guard below to fail fast with
/// an actionable error when the bundle is missing (esbuild failure,
/// partial rm -rf, freshly cloned checkout without `pnpm run
/// prepublishOnly`, etc.) instead of spawning Node into a dying
/// require() chain.
const CocoonBundleProbe:&str =
	"../Cocoon/Target/Bootstrap/Implementation/Cocoon/Main.js";

const HandshakeTimeoutMilliseconds:u64 = 60000;

const HealthCheckIntervalSeconds:u64 = 5;

const MaxRestartAttempts:u32 = 3;

const RestartWindowSeconds:u64 = 300;

// Global state for Cocoon process management
static CocoonState:Lazy<Arc<Mutex<CocoonProcessState::CocoonProcessState>>> =
	Lazy::new(|| {
		Arc::new(Mutex::new(CocoonProcessState::CocoonProcessState::default()))
	});

static CocoonHealth:Lazy<Arc<Mutex<HealthMonitor>>> =
	Lazy::new(|| Arc::new(Mutex::new(HealthMonitor::new())));

/// Last-known PID of the Cocoon child process. Mirrored here so callers can
/// read it without taking the async `CocoonState` mutex (e.g. from IPC
/// handlers such as `extensionHostStarter:start`). Set after spawn and
/// cleared on shutdown. `0` means "not running".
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

/// The main entry point for initializing the Cocoon sidecar process manager.
/// This orchestrates the complete initialization sequence including:
/// - Validating feature flags and dependencies
/// - Launching the Cocoon process with proper configuration
/// - Establishing gRPC communication
/// - Performing the initialization handshake
/// - Setting up process health monitoring
/// # Arguments
/// * `ApplicationHandle` - Tauri application handle for path resolution
/// * `Environment` - Mountain environment containing application state and
///   services
/// # Returns
/// * `Ok(())` - Cocoon initialized successfully and ready to accept extension
///   requests
/// * `Err(Error::Common::Enum)` - Initialization failed with detailed error
///   context
/// # Errors
/// - `FileSystemNotFound`: Bootstrap script not found
/// - `IPCError`: Failed to spawn process or establish gRPC connection
/// # Example
/// ```rust,no_run
/// # use Mountain::ProcessManagement::CocoonManagement::InitializeCocoon;
/// # async fn example(
/// # 	app_handle: tauri::AppHandle,
/// # 	environment: std::sync::Arc<
/// # 		Mountain::Environment::MountainEnvironment::MountainEnvironment,
/// # 	>,
/// # ) -> Result<(), Common::Error::Common::Enum> {
/// InitializeCocoon(&app_handle, &environment).await?;
/// # Ok(())
/// # }
/// ```
pub async fn InitializeCocoon(
	ApplicationHandle:&AppHandle,

	Environment:&Arc<MountainEnvironment>,
) -> Result<(), Common::Enum> {
	dev_log!(
		"cocoon",
		"[CocoonManagement] Initializing Cocoon sidecar manager..."
	);

	// Atom N1: `debug-mountain-only` / `release-mountain-only` profiles set
	// Spawn=false so Mountain boots without the extension host.
	// Extension-related IPC returns the empty-state envelope; the workbench
	// loads but no extension activates. Useful for integration tests that
	// exercise Mountain in isolation and for the smallest shippable surface.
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

/// Atom I6: post-shutdown hard-kill. Called by RuntimeShutdown after the
/// `$shutdown` gRPC notification has been sent (and either succeeded or
/// timed out). Grabs the stored `Child` handle and force-terminates it if
/// still alive, then resets CocoonState. This plugs the "Mountain exits
/// cleanly but child stays running" leak that leads to zombie-Cocoon
/// zombies holding the gRPC port.
/// Call AFTER the graceful $shutdown attempt - we don't want to race the
/// child's own cleanup. Safe to call with no stored child (no-op).
pub async fn HardKillCocoon() { self::HardKillCocoon::Fn().await }
