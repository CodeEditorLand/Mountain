//! # LibraryMountain::Binary::Service::AirStart::LaunchAndConnectAir: spawn and connect Air
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, Environment) -> Result<(), String>`: resolves the
//!   Air binary, spawns it detached, drains its output, reaps the child and
//!   connects via Vine as air-main.
//! - The spawn publishes `LAND_REACTOR_INDEXING=1` when this Mountain was
//!   compiled with the `ReactorBackend` plan umbrella and `0` otherwise, so a
//!   Reactor profile runs the Air `ReactorIndexer` when the sidecar carries
//!   `ReactorIndexing`, while base profiles always select Air's legacy path.
//!
//! ## Limits
//!
//! - Compiled only with the AirIntegration feature.

/// Resolves the Air binary, spawns it detached, drains its output, reaps the
/// child and connects via Vine as `air-main`.
#[cfg(feature = "AirIntegration")]
pub(super) async fn Fn(
	ApplicationHandle:AppHandle,

	_Environment:Arc<MountainEnvironment>,
) -> Result<(), String> {
	dev_log!("grpc", "[AirStart] Resolving Air sidecar binary path...");

	// Air builds into its own per-element Target dir
	// (`Element/Air/.cargo/config.toml`), profile-matched to Mountain's.
	let Profile = if cfg!(debug_assertions) { "debug" } else { "release" };

	// Rust binaries carry the platform's executable suffix; a literal `Air`
	// never exists on Windows (only `Air.exe` does).
	let AirName =
		if Hosted::Platform::Is_Windows::Const { "Air.exe" } else { "Air" };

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
			// The workspace build places `Air[.exe]` beside `Mountain[.exe]`
			// in the shared `Target/<profile>` directory.
			let ExeDir = std::env::current_exe().ok()?.parent()?.to_path_buf();

			let Candidate = ExeDir.join(AirName);

			Candidate.exists().then_some(Candidate)
		})
		.or_else(|| {
			// Mountain exe lives at Element/Mountain/Target/<profile>/<name>;
			// hop to the sibling element: Element/Air/Target/<profile>/Air.
			let ExeDir = std::env::current_exe().ok()?.parent()?.to_path_buf();

			let Candidate =
				ExeDir.join(format!("../../../Air/Target/{Profile}/{AirName}"));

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
	let SpawnResult =
		crate::ProcessManagement::HiddenCommand::Tokio(&BinaryPath)
			.env("VINE_AUTH_TOKEN", Vine::Security::Token::SessionToken::Fn())
			.env("AIR_GRPC_ADDRESS", Vine::Policy::Endpoint::AirAddress::Const)
			// The Air daemon is a separate binary: its `ReactorIndexing`
			// feature compiles both paths and this runtime gate selects the
			// single-owner actor. Mountain's ReactorBackend plan is the
			// profile/tier authority; base profiles keep the legacy path even
			// when a previously built Air binary carries the feature.
			.env(
				"LAND_REACTOR_INDEXING",
				if cfg!(feature = "ReactorBackend") { "1" } else { "0" },
			)
			// Air's Configuration layer reads `AIR_GRPC_BIND_ADDRESS` (prefix
			// `AIR_` + `grpc.bind_address`); `AirgRPCAddress` above is kept
			// for the AirClient-side convention.
			.env(
				"AIR_GRPC_BIND_ADDRESS",
				Vine::Policy::Endpoint::AirAddress::Const,
			)
			.env(
				"AIR_LOG_DIR",
				std::env::var("AIR_LOG_DIR").unwrap_or_else(|_| {
					format!("{}/air-log", Common::Probe::Scratch::Tmp::Const)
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
				let mut Reader = BufReader::new(Stdout).lines();

				use tokio::io::{AsyncBufReadExt, BufReader};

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
				let mut Reader = BufReader::new(Stderr).lines();

				use tokio::io::{AsyncBufReadExt, BufReader};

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

	let Address =
		format!("http://{}", Vine::Policy::Endpoint::AirAddress::Const);

	match Vine::Client::Connection::ConnectToSideCar::Fn(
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

	use std::path::PathBuf;

	use tauri::Manager;

	Ok(())
}

use std::sync::Arc;

use tauri::AppHandle;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
