//! # LibraryMountain::Binary::Service::AirStart::LaunchAndConnectAir: spawn and connect Air
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, Environment) -> Result<(), String>`: resolves the
//!   Air binary, installs the shared exit hook, launches Air through the shared
//!   `Hosted::Platform::Process::Supervisor` with a declarative
//!   `ChildSpecification` named `"air"` (owned lease, shutdown order 10,
//!   `Immediate` readiness, `Restart_Policy::Never`, correlated stdout/stderr
//!   log sink), then connects via Vine as air-main.
//! - `MUST` attach the owned lease immediately after spawn and before any IO
//!   forwarding or await so Air and its descendants do not outlive Mountain;
//!   the supervisor does this in its spawn observer and emits `Lease_Failed`
//!   (logged) when attachment fails, keeping Air running in degraded mode.
//! - The spawn publishes `LAND_REACTOR_INDEXING=1` when this Mountain was
//!   compiled with the `ReactorBackend` plan umbrella and `0` otherwise, so a
//!   Reactor profile runs the Air `ReactorIndexer` when the sidecar carries
//!   `ReactorIndexing`, while base profiles always select Air's legacy path.
//! - `MUST` log Air's stdout/stderr lines as `[Air stdout]` / `[Air stderr]`
//!   through the supervisor log sink and log the exit status once the
//!   supervisor observes the natural exit; the supervisor actor reaps the child
//!   and releases the PID-scoped `"air"` lease when Air exits.
//!
//! ## Limits
//!
//! - Compiled only with the AirIntegration feature.
//! - Spawn failures and a failed Vine connect are logged and degrade to running
//!   without Air; this function still returns `Ok(())`.

/// Resolves the Air binary, launches it through the shared process supervisor,
/// and connects via Vine as `air-main`.
#[cfg(feature = "AirIntegration")]
pub(super) async fn Fn(
	ApplicationHandle: AppHandle,

	_Environment: Arc<MountainEnvironment>,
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
	let BinaryPath: Option<PathBuf> = ApplicationHandle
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
			let Candidate = PathBuf::from(Hosted::Environment::Read::String(
				"CARGO_TARGET_DIR",
			)?)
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

	// Air is a Mountain-owned sidecar: the shared process supervisor keeps a
	// kill-on-close Windows job (Unix process group) so Air and every
	// descendant it spawns terminate with Mountain instead of outliving it.
	Hosted::Platform::Process::Ownership::Install_Exit_Hook::Fn();

	let mut Command = Hosted::Process::Specification::Specification::New(&BinaryPath);

	Command.Environment = vec![
		(
			"VINE_AUTH_TOKEN".to_string(),
			Vine::Security::Token::SessionToken::Fn().to_string(),
		),
		(
			"AIR_GRPC_ADDRESS".to_string(),
			Vine::Policy::Endpoint::AirAddress::Const.to_string(),
		),
		// The Air daemon is a separate binary: its `ReactorIndexing`
		// feature compiles both paths and this runtime gate selects the
		// single-owner actor. Mountain's ReactorBackend plan is the
		// profile/tier authority; base profiles keep the legacy path even
		// when a previously built Air binary carries the feature.
		(
			"LAND_REACTOR_INDEXING".to_string(),
			(if cfg!(feature = "ReactorBackend") { "1" } else { "0" })
				.to_string(),
		),
		// Air's Configuration layer reads `AIR_GRPC_BIND_ADDRESS` (prefix
		// `AIR_` + `grpc.bind_address`); `AirgRPCAddress` above is kept
		// for the AirClient-side convention.
		(
			"AIR_GRPC_BIND_ADDRESS".to_string(),
			Vine::Policy::Endpoint::AirAddress::Const.to_string(),
		),
		(
			"AIR_LOG_DIR".to_string(),
			Hosted::Environment::Read::String("AIR_LOG_DIR").unwrap_or_else(
				|| format!("{}/air-log", Common::Probe::Scratch::Tmp::Const),
			),
		),
	];

	Command.Stdin = Hosted::Process::Stdin::Stdin::Null;

	Command.KillGrace = std::time::Duration::from_millis(500);

	let Specification =
		Hosted::Platform::Process::Supervisor::Child_Specification::ChildSpecification::New(
			"air", Command,
		)
		.With_Shutdown_Order(10)
		.With_Lease_Grace(std::time::Duration::from_millis(500))
		.With_Event_Sink(Arc::new(|Event| {
			use Hosted::Platform::Process::Supervisor::Supervisor_Event::Supervisor_Event;

			match Event {
				Supervisor_Event::Spawned { PID, Lease_Attached, .. } => {
					if Lease_Attached {
						dev_log!(
							"grpc",
							"[AirStart] Air PID {} is owned by the shared \
							 process lease",
							PID
						);
					}

					dev_log!(
						"grpc",
						"[AirStart] Air spawned successfully (pid={})",
						PID
					);
				},

				Supervisor_Event::Lease_Failed { PID, Message, .. } => {
					dev_log!(
						"grpc",
						"warn: [AirStart] failed to attach a kill-on-close \
						 lease to Air PID {}: {}",
						PID,
						Message
					);
				},

				Supervisor_Event::Log(Record) => {
					dev_log!(
						"grpc",
						"[Air {}] {}",
						Record.Stream.Label(),
						Record.Line
					);
				},

				Supervisor_Event::Exited { Status, ExitCode, .. } => {
					dev_log!(
						"grpc",
						"[AirStart] Air exited (status={:?}, code={:?})",
						Status,
						ExitCode
					);
				},

				Supervisor_Event::Failed { Message, .. } => {
					dev_log!(
						"grpc",
						"warn: [AirStart] Air wait error: {}",
						Message
					);
				},

				_ => {},
			}
		}));

	let Handle =
		match Hosted::Platform::Process::Supervisor::Runtime::Start::Fn(
			Specification,
		)
		.await
		{
			Ok(Handle) => Handle,

			Err(Error) => {
				dev_log!(
					"grpc",
					"warn: [AirStart] Failed to spawn Air ({}); running \
					 without Air",
					Error
				);

				return Ok(());
			},
		};

	// The supervisor actor owns the child handle from here: it forwards
	// stdout/stderr, reaps the child, logs the exit status and releases the
	// PID-scoped `"air"` lease when Air exits. Keep the handle alive so a
	// later snapshot/stop can observe it.
	let _ = Handle;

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
