//! # LibraryMountain::Binary::Service::AirStart::LaunchAndConnectAir: spawn and connect Air
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, Environment) -> Result<(), String>`: resolves the
//!   Air binary, installs the shared exit hook, spawns it as an owned child
//!   (kill-on-close Windows Job Object lease retained in the named registry
//!   under `"air"`; Unix process group), drains its output, reaps the child and
//!   connects via Vine as air-main.
//! - `MUST` attach the owned lease immediately after spawn and before any IO
//!   forwarding or await so Air and its descendants do not outlive Mountain; a
//!   failed attachment is logged and Air keeps running in degraded mode.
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

	// Air is a Mountain-owned sidecar: the shared process lease keeps a
	// kill-on-close Windows job (Unix process group) so Air and every
	// descendant it spawns terminate with Mountain instead of outliving it.
	// The child handle is still reaped by the wait task below; the lease, not
	// the handle, is what survives a crash or forced exit.
	Hosted::Platform::Process::Install_Exit_Hook();

	let mut AirCommand =
		crate::ProcessManagement::HiddenCommand::Tokio(&BinaryPath);

	AirCommand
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
		.env("AIR_GRPC_BIND_ADDRESS", Vine::Policy::Endpoint::AirAddress::Const)
		.env(
			"AIR_LOG_DIR",
			std::env::var("AIR_LOG_DIR").unwrap_or_else(|_| {
				format!("{}/air-log", Common::Probe::Scratch::Tmp::Const)
			}),
		)
		.stdin(std::process::Stdio::null())
		.stdout(std::process::Stdio::piped())
		.stderr(std::process::Stdio::piped());

	#[cfg(unix)]
	AirCommand.process_group(0);

	let SpawnResult = AirCommand.spawn();

	let mut Child = M!(Take_Ok(SpawnResult, C, Error, {
		dev_log!(
			"grpc",
			"warn: [AirStart] Failed to spawn Air ({}); running without Air",
			Error
		);

		return Ok(());
	}));

	let PID = Child.id().unwrap_or(0);

	match Hosted::Platform::Process::Lease::Attach(
		PID,
		Hosted::Platform::Process::Policy::Owned,
		std::time::Duration::from_millis(500),
	) {
		Ok(Air_Lease) => {
			let _ = Hosted::Platform::Process::Registry::Hold("air", Air_Lease);

			dev_log!(
				"grpc",
				"[AirStart] Air PID {} is owned by the shared process lease",
				PID
			);
		},

		Err(Error) => {
			dev_log!(
				"grpc",
				"warn: [AirStart] failed to attach a kill-on-close lease to \
				 Air PID {}: {}",
				PID,
				Error
			);
		},
	}

	dev_log!("grpc", "[AirStart] Air spawned successfully (pid={})", PID);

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

		// Reap descendants that outlived Air: releasing the PID-scoped lease
		// closes the job handle (kill-on-close) or terminates the Unix process
		// group. A newer Air lease under the same name is left untouched.
		let _ = Hosted::Platform::Process::Registry::Release_PID("air", PID);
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
