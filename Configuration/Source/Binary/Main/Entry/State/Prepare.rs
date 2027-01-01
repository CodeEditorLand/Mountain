//! # LibraryMountain::Binary::Main::Entry::State::Prepare: application state, workspace, scheduler and port
//!
//! ## Contract
//!
//! - `Fn(InitialFolders, WorkSpaceConfigurationPath, Route) ->
//!   Option<Prepared::StatePrepared>`: hydrates telemetry env, initializes the
//!   Mountain telemetry tier, builds ApplicationState::default(), resolves the
//!   launch workspace through `CLIParse::Fn`, seeds either the parsed
//!   `.code-workspace` folders plus configuration path or the single-folder
//!   directory list, publishes the initial window query, creates the shared
//!   state Arc and Echo scheduler, selects the localhost port and builds its
//!   URL.
//! - Refuses a missing free port by logging and returning None.
//!
//! ## Limits
//!
//! - Does not resolve the log level, build the Tauri app or run the event loop.

/// Builds state and workspace, scheduler, port and localhost URL.
pub async fn Fn(
	InitialFolders:Vec<std::path::PathBuf>,

	WorkSpaceConfigurationPath:Option<std::path::PathBuf>,

	Route:crate::Route::Record::RouteRecordRow,
) -> Option<super::Prepared::StatePrepared> {

	// ---------------------------------------------------------------------
	// [Boot] [Telemetry] Hydrate runtime env from compile-baked
	// Constants so spawned children (Cocoon Node, Sky webview)
	// see the same OTLP config Mountain itself was built with - even
	// when the user invokes the bare binary without sourcing
	// `.env.Land.Telemetry`. Idempotent + debug-only.
	// ---------------------------------------------------------------------
	crate::Binary::Build::Support::Telemetry::HydrateRuntimeEnvironment::Fn();

	// ---------------------------------------------------------------------
	// [Boot] [Common::Telemetry] Stores the Mountain tier for OTLP
	// span enrichment and emits the session-start span. No-op in
	// release builds or when the OTLP gate is closed.
	// ---------------------------------------------------------------------
	Common::Telemetry::Initialize::Fn(Common::Telemetry::Tier::TelemetryTier::Mountain)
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
	// something to walk. Precedence: --Workspace -> --Folder flags -> Open
	// env -> RecentlyOpened -> CWD walk-up -> HOME. A `.code-workspace` file
	// opens multi-root mode: its parsed folders seed state and its path is
	// recorded as the workspace configuration path so the renderer and
	// extension host receive the same workspace identity. See CLIParse::Fn.
	// -------------------------------------------------------------------
	{
		use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO;

		let Launch = crate::Binary::Initialize::CLIParse::Fn(
			InitialFolders,

			WorkSpaceConfigurationPath,
		);

		// Publish the resolved launch target for `WindowBuild`'s initial URL
		// (`?workspace=` for multi-root, `?folder=` otherwise), so every
		// workbench route (including Embedded/Minimal) boots directly into the
		// same workspace state was seeded with. `CLIParse` already applies the
		// full precedence, so explicit user input still wins over the recent
		// list.
		#[cfg(feature = "RouteWindow")]
		crate::Binary::Build::Builder::WindowBuild::FolderQuery::SetInitialWorkspace(
			Launch.WorkspaceFile.clone(),

			Launch.Folders.first().cloned(),
		);

		if let Some(WorkspaceFile) = Launch.WorkspaceFile.as_ref() {
			// Record the configuration file before replacing folders so the
			// workspace identifier, memento path and extension-host init data
			// all derive from the `.code-workspace` path.
			#[cfg(not(feature = "ReactorWorkspaceState"))]
			AppState
				.Workspace
				.SetConfigurationPath(Some(WorkspaceFile.clone()));

			#[cfg(feature = "ReactorWorkspaceState")]
			AppState
				.Workspace
				.SetConfigurationPath(Some(WorkspaceFile.clone()))
				.await;

			let mut Folders:Vec<WorkSpaceFolderStateDTO> = Vec::new();

			for Folder in Launch.WorkspaceFolders.iter() {
				match WorkSpaceFolderStateDTO::New(
					Folder.URI.clone(),

					Folder.Name.clone(),

					Folder.Index,
				) {
					Ok(DTO) => Folders.push(DTO),

					Err(Error) => {
						dev_log!(
							"lifecycle",

							"warn: [Boot] [Workspace] Failed to build \
							 workspace folder DTO for {}: {}",
							Folder.URI,

							Error
						);
					},
				}
			}

			if !Folders.is_empty() {
				#[cfg(not(feature = "ReactorWorkspaceState"))]
				AppState.Workspace.SetWorkSpaceFolders(Folders);

				#[cfg(feature = "ReactorWorkspaceState")]
				AppState.Workspace.SetWorkSpaceFolders(Folders).await;
			}

			dev_log!(
				"lifecycle",

				"[Boot] [Workspace] Seeded workspace '{}' from {} with {} \
				 folder(s).",
				Launch.WorkspaceName.as_deref().unwrap_or("Workspace"),

				WorkspaceFile.display(),

				Launch.WorkspaceFolders.len()
			);
		} else if Launch.Folders.is_empty() {
			dev_log!(
				"lifecycle",

				"[Boot] [Workspace] No initial folders resolved - editor will open in \"no folder\" mode."
			);
		} else {
			let mut Folders:Vec<WorkSpaceFolderStateDTO> = Vec::new();

			for (Index, Path) in Launch.Folders.iter().enumerate() {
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
					Ok(DTO) => Folders.push(DTO),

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
				#[cfg(not(feature = "ReactorWorkspaceState"))]
				AppState.Workspace.SetWorkSpaceFolders(Folders);

				#[cfg(feature = "ReactorWorkspaceState")]
				AppState.Workspace.SetWorkSpaceFolders(Folders).await;

				dev_log!(
					"lifecycle",

					"[Boot] [Workspace] Seeded {} workspace folder(s).",

					Launch.Folders.len()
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

	Some(super::Prepared::StatePrepared {
		AppStateArc:AppStateArcForClosure,
		Scheduler,
		ServerPort,
		LocalhostURL,
		Route,
	})
}

use std::sync::Arc;

use Echo::Scheduler::{
	Builder::SchedulerBuilder as SchedulerBuilder,
	EchoScheduler as Scheduler,
};

use crate::{
	ApplicationState::State::ApplicationState::{
		SharedApplicationState::ApplicationStateSharedApplicationState as SharedApplicationState,
		StateApplicationState as ApplicationState,
	},
	Binary::Initialize::PortSelector::{
		BuildURL::Fn as BuildPortURL,
		Select::Fn as SelectPort,
	},
	dev_log,
};
