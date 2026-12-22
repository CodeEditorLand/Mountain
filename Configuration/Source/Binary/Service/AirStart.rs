//! # LibraryMountain::Binary::Service::AirStart: Air daemon sidecar startup
//!
//! ## Contract
//!
//! - `Fn(<ApplicationHandle>, <Environment>) -> Result<(), String>`: resolves
//!   the Air binary (Tauri resources, `CARGO_TARGET_DIR`, sibling element
//!   target, CWD-relative), spawns it detached with `AIR_GRPC_ADDRESS`,
//!   `AIR_GRPC_BIND_ADDRESS` (`[::1]:50053`) and `AIR_LOG_DIR`, drains
//!   stdout/stderr, reaps the child and connects via Vine as `air-main`.
//! - `MUST` return `Ok(())` on every failure path: `Spawn=0|false`, a disabled
//!   `AirIntegration` feature, a missing binary, a spawn failure or a gRPC
//!   connect failure degrade to a logged warning (mechanism: `match`/`Result`
//!   arms returning `Ok(())`).
//! - `MUST NOT` hold the child handle: the reaper task owns it, so Air's
//!   lifetime is independent of Mountain.
//!
//! ## Limits
//!
//! - Does not restart an Air process that exits, and does not retry a failed
//!   connect beyond `ConnectToSideCar`'s own loop.
//! - Air is non-essential; the workbench runs without it.

use std::sync::Arc;

use tauri::AppHandle;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

/// Spawns and connects to the Air daemon sidecar.
///
/// Spawn is gated on the `AirIntegration` Cargo feature and the `Spawn` env
/// var (`0` or `false` disables it). Returns `Ok(())` regardless of outcome;
/// Air is non-essential and Mountain degrades when it is unavailable.
pub async fn Fn(
	_ApplicationHandle:&AppHandle,

	_Environment:&Arc<MountainEnvironment>,
) -> Result<(), String> {

	// `Spawn=0|false` disables sidecar spawn for tests and the
	// smallest-shippable-surface Mountain-only profile.
	if matches!(std::env::var("Spawn").as_deref(), Ok("0") | Ok("false")) {
		dev_log!("grpc", "[AirStart] Skipping Air spawn (Spawn=false)");

		return Ok(());
	}

	#[cfg(feature = "AirIntegration")]
	{
		LaunchAndConnectAir(_ApplicationHandle.clone(), _Environment.clone())
			.await
	}

	#[cfg(not(feature = "AirIntegration"))]
	{
		dev_log!(
			"grpc",

			"[AirStart] AirIntegration feature disabled; skipping spawn \
			 (workbench runs without Air)"
		);

		Ok(())
	}
}

/// Resolves the Air binary, spawns it detached, drains its output, reaps the
/// child and connects via Vine as `air-main`.
#[cfg(feature = "AirIntegration")]
async fn LaunchAndConnectAir(
	ApplicationHandle:AppHandle,

	_Environment:Arc<MountainEnvironment>,
) -> Result<(), String> {

	use std::path::PathBuf;

	use tauri::Manager;

	dev_log!("grpc", "[AirStart] Resolving Air sidecar binary path...");

	// Air builds into its own per-element Target dir
	// (`Element/Air/.cargo/config.toml`), profile-matched to Mountain's.
	let Profile = if cfg!(debug_assertions) { "debug" } else { "release" };

	// Rust binaries carry the platform's executable suffix; a literal `Air`
	// never exists on Windows (only `Air.exe` does).
	let AirName = if cfg!(windows) { "Air.exe" } else { "Air" };

	// Try the Tauri sidecar resolver first (release / bundled - SignBundle.sh
	// copies Air into Contents/Resources). Dev fallbacks: explicit
	// CARGO_TARGET_DIR, repo layout relative to the running Mountain binary
	// (CWD-independent), then CWD-relative for `cargo run` from `Land/`.
	let BinaryPath:Option<PathBuf> = ApplicationHandle
		.path()
		.resolve(AirName, tauri::path::BaseDirectory::Resource)
		.ok()
		.filter(|P| P.exists())
		.or_else(|| {
			ApplicationHandle
				.path()
				.resolve("Air", tauri::path::BaseDirectory::Resource)
				.ok()
				.filter(|P| P.exists())
		})
		.or_else(|| {
			let Candidate = std::env::var("CARGO_TARGET_DIR")
				.map(PathBuf::from)
				.ok()?
				.join(AirName);

			Candidate.exists().then_some(Candidate)
		})
		.or_else(|| {
			// Mountain exe lives at Element/Mountain/Target/<profile>/<name>;
			// hop to the sibling element: Element/Air/Target/<profile>/Air.
			let ExeDir = std::env::current_exe().ok()?.parent()?.to_path_buf();

			let Candidate = ExeDir
				.join(format!("../../../Air/Target/{Profile}/{AirName}"));

			Candidate.exists().then_some(Candidate)
		})
		.or_else(|| {
			let Candidate = PathBuf::from(format!(
				"Element/Air/Target/{Profile}/{AirName}"
			));

			Candidate.exists().then_some(Candidate)
		});

	let BinaryPath = M!(Take_Some_Or(BinaryPath, P, {
		dev_log!(
			"grpc",

			"warn: [AirStart] Air binary not found in resources or \
			 target/debug; running without Air"
		);

		return Ok(());
	}));

	dev_log!(
		"grpc",

		"[AirStart] Spawning Air binary at: {}",

		BinaryPath.display()
	);

	// Spawn detached so Air's lifecycle is independent of Mountain's
	// boot path. Mountain holds no Child handle - Air manages its own
	// shutdown via SIGTERM from the OS or its own gRPC `Shutdown` RPC.
	let SpawnResult = tokio::process::Command::new(&BinaryPath)
		.env("VINE_AUTH_TOKEN", Vine::Security::SessionToken())
		.env("AIR_GRPC_ADDRESS", Vine::Policy::AirAddress)

		// Air's Configuration layer reads `AIR_GRPC_BIND_ADDRESS` (prefix
		// `AIR_` + `grpc.bind_address`); `AirGRPCAddress` above is kept
		// for the AirClient-side convention.
		.env("AIR_GRPC_BIND_ADDRESS", Vine::Policy::AirAddress)
		.env(
			"AIR_LOG_DIR",

			std::env::var("AIR_LOG_DIR").unwrap_or_else(|_| {
				format!("{}/air-log", Common::Probe::Scratch::Tmp)
			}),
		)
		.stdin(std::process::Stdio::null())
		.stdout(std::process::Stdio::piped())
		.stderr(std::process::Stdio::piped())
		.spawn();

	let mut Child = M!(Take_Ok(SpawnResult, C, Error, {
		dev_log!(
			"grpc",

			"warn: [AirStart] Failed to spawn Air ({}); running without Air",

			Error
		);

		return Ok(());
	}));

	dev_log!(
		"grpc",

		"[AirStart] Air spawned successfully (pid={:?})",

		Child.id()
	);

	// Drain Air's stdout/stderr into Mountain's dev log so the user
	// can diagnose Air-side issues from a single log stream.
	match Child.stdout.take() {
		Some(Stdout) => {
			tokio::spawn(async move {
				use tokio::io::{AsyncBufReadExt, BufReader};

				let mut Reader = BufReader::new(Stdout).lines();

				while let Ok(Some(Line)) = Reader.next_line().await {
					dev_log!("grpc", "[Air stdout] {}", Line);
				}
			});
		},

		None => {},
	}

	match Child.stderr.take() {
		Some(Stderr) => {
			tokio::spawn(async move {
				use tokio::io::{AsyncBufReadExt, BufReader};

				let mut Reader = BufReader::new(Stderr).lines();

				while let Ok(Some(Line)) = Reader.next_line().await {
					dev_log!("grpc", "[Air stderr] {}", Line);
				}
			});
		},

		None => {},
	}

	// Reap the child in a detached task so the OS doesn't keep a
	// zombie around when Air exits.
	tokio::spawn(async move {
		match Child.wait().await {
			Ok(Status) => {
				dev_log!("grpc", "[AirStart] Air exited (status={:?})", Status)
			},
			Err(Error) => {
				dev_log!("grpc", "warn: [AirStart] Air wait error: {}", Error)
			},
		}
	});

	// Connect via Vine. Air's gRPC server takes ~150 ms to become
	// listenable; ConnectToSideCar handles the retry loop.

	let Address = format!("http://{}", Vine::Policy::AirAddress);

	match Vine::Client::ConnectToSideCar::Fn(
		"air-main".to_string().clone(),

		Address.clone(),
	)
	.await
	{
		Ok(()) => {
			dev_log!(
				"grpc",

				"[AirStart] Air gRPC connection established at {}",

				Address
			);
		},

		Err(Error) => {
			dev_log!(
				"grpc",

				"warn: [AirStart] Air spawned but gRPC connect failed ({}); \
				 workbench continues in degraded mode",
				Error
			);
		},
	}

	Ok(())
}
