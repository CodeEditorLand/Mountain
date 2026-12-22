//! # LibraryMountain::Binary::Main::Entry::State: application state, workspace, scheduler and port
//!
//! ## Contract
//!
//! - `Fn(InitialFolders, Route) -> Option<Prepared>`: hydrates telemetry env,
//!   initializes the Mountain telemetry tier, builds
//!   `ApplicationState::default()`, seeds workspace folders from the CLI
//!   folders, creates the shared state Arc and Echo scheduler, selects the
//!   localhost port and builds its URL.
//! - Refuses a missing free port by logging and returning `None` (mechanism:
//!   `M!` on `SelectPort`).
//!
//! ## Limits
//!
//! - Does not resolve the log level, build the Tauri app or run the event loop;
//!   `Window` and `Run` own those steps.
//!
//! Because: every workspace-dependent subsystem reads the seeded state, the
//! scheduler and the localhost port once this step returns.

use std::sync::Arc;

use Echo::Scheduler::{
	Builder::Struct as SchedulerBuilder,
	Struct as Scheduler,
};

use crate::{
	ApplicationState::State::ApplicationState::{
		ApplicationState,
		SharedApplicationState,
	},
	Binary::Initialize::PortSelector::{
		BuildURL as BuildPortURL,
		Select as SelectPort,
	},
	dev_log,
};

/// The boot values prepared before Tauri builder construction.
pub struct Prepared {

	/// Shared application state managed by Tauri.
	pub AppStateArc:SharedApplicationState,

	/// Echo scheduler handle used by setup and graceful shutdown.
	pub Scheduler:Arc<Scheduler>,

	/// Selected localhost port for the embedded server.
	pub ServerPort:u16,

	/// Localhost URL built from `ServerPort`.
	pub LocalhostURL:String,

	/// The resolved build-organization route record.
	pub Route:crate::Route::Struct,
}

/// Builds state and workspace, scheduler, port and localhost URL.
pub async fn Fn(
	InitialFolders:Vec<std::path::PathBuf>,

	Route:crate::Route::Struct,
) -> Option<Prepared> {

	// ---------------------------------------------------------------------
	// [Boot] [Telemetry] Hydrate runtime env from compile-baked
	// Constants so spawned children (Cocoon Node, Sky webview)
	// see the same OTLP config Mountain itself was built with -
	// even when the user invokes the bare binary without sourcing
	// `.env.Land.Telemetry`. Idempotent + debug-only.
	// ---------------------------------------------------------------------
	crate::Binary::Build::Telemetry::HydrateRuntimeEnvironment::Fn();

	// ---------------------------------------------------------------------
	// [Boot] [Common::Telemetry] Stores the Mountain tier for OTLP
	// span enrichment and emits the session-start span. No-op in
	// release builds or when the OTLP gate is closed.
	// ---------------------------------------------------------------------
	Common::Telemetry::Initialize::Fn(Common::Telemetry::Tier::Enum::Mountain)
		.await;

	// ---------------------------------------------------------------------
	// [Boot] [State] ApplicationState (using StateBuild module)
	// ---------------------------------------------------------------------
	dev_log!("lifecycle", "[Boot] [State] Building ApplicationState...");

	// Create application state directly with `ApplicationState::default()`.
	let AppState = ApplicationState::default();

	// -------------------------------------------------------------------
	// [Boot] [Workspace] Seed initial workspace folders so every extension
	// that calls `vscode.workspace.findFiles(...)` at activation has
	// something to walk. Precedence: --folder flags -> positional dirs ->
	// Open env -> RecentlyOpened -> CWD walk-up -> HOME. See
	// CLIParse::ParseWorkSpaceFolders.
	// -------------------------------------------------------------------
	{
		let InitialFolderPaths =
			crate::Binary::Initialize::CLIParse::ParseWorkSpaceFolders(
				InitialFolders,
			);

		if InitialFolderPaths.is_empty() {
			dev_log!(
				"lifecycle",

				"[Boot] [Workspace] No initial folders resolved - editor will open in \"no folder\" mode."
			);
		} else {
			use crate::ApplicationState::DTO::WorkSpaceFolderStateDTO::WorkSpaceFolderStateDTO;

			let mut Folders:Vec<WorkSpaceFolderStateDTO> = Vec::new();

			for (Index, Path) in InitialFolderPaths.iter().enumerate() {
				match WorkSpaceFolderStateDTO::New(
					M!(Take_Ok(url::Url::from_directory_path(Path), U, (), {
						dev_log!(
							"lifecycle",

							"warn: [Boot] [Workspace] Failed to build URL for {}; skipping",

							Path.display()
						);

						continue;
					})),

					Path.file_name()
						.and_then(|N| N.to_str())
						.map(str::to_string)
						.unwrap_or_else(|| Path.display().to_string()),

					Index,
				) {
					Ok(Dto) => Folders.push(Dto),

					Err(Error) => {
						dev_log!(
							"lifecycle",

							"warn: [Boot] [Workspace] Failed to build folder DTO for {}: {}",

							Path.display(),

							Error
						);
					},
				}
			}

			if !Folders.is_empty() {
				// Seed state directly; Cocoon is not yet spawned at this
				// point, so there is no sidecar to notify. The initial
				// workspace makes it to Cocoon via
				// `InitializeExtensionHost`'s
				// `workspace` payload during its handshake instead.
				AppState.Workspace.SetWorkSpaceFolders(Folders);

				dev_log!(
					"lifecycle",

					"[Boot] [Workspace] Seeded {} workspace folder(s).",

					InitialFolderPaths.len()
				);
			}
		}
	}

	dev_log!(
		"lifecycle",

		"[Boot] [State] ApplicationState created with {} workspace folders.",

		AppState.Workspace.GetWorkSpaceFolders().len()
	);

	// Create Arc for application state to be managed by Tauri
	let AppStateArcForClosure:SharedApplicationState = Arc::new(AppState);

	// ---------------------------------------------------------------------
	// [Boot] [Runtime] Scheduler handles via Echo's `SchedulerBuilder`
	// ---------------------------------------------------------------------
	let Scheduler = Arc::new(SchedulerBuilder::Create().Build());

	TraceStep!("[Boot] [Echo] Scheduler handles prepared.");

	// ---------------------------------------------------------------------
	// [Boot] [Localhost] Port selection (using PortSelector module)
	// ---------------------------------------------------------------------
	let ServerPort = M!(Let_Some(SelectPort(), ServerPort, {
		dev_log!(
			"lifecycle",

			"error: [Boot] [Localhost] No free port available"
		);

		return None;
	}));

	let LocalhostURL = BuildPortURL(ServerPort);

	Some(Prepared {
		AppStateArc:AppStateArcForClosure,
		Scheduler,
		ServerPort,
		LocalhostURL,
		Route,
	})
}
