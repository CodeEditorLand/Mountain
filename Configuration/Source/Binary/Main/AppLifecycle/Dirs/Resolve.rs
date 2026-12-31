//! # LibraryMountain::Binary::Main::AppLifecycle::Dirs::Resolve: userdata directory preparation
//!
//! ## Contract
//!
//! - `Fn(App, ApplicationState) -> JoinHandle<()>`: resolves the Tauri
//!   app-data/home dirs and the static application root, publishes the Wind
//!   userdata and application-root paths, hands the global memento path to
//!   Memento, boots the workspace memento path/hydration for a seeded workspace
//!   (`MementoWorkSpace::Boot`), and returns the blocking task that creates the
//!   userdata directories, writes default files and seeds
//!   `Common::Domain::Profile::Layout::File::TrustSettingKey::Const` and the
//!   upstream AI-disable setting key resolved through the generated
//!   `ConfigurationModel` symbol lookup (skipped when the selected upstream
//!   version lacks or renames the symbol).
//!
//! ## Limits
//!
//! - Directory creation, default-file writes and settings-policy injection run
//!   on the blocking pool; callers must await the returned handle.

/// Resolves userdata paths and spawns the blocking directory/trust setup task.
pub fn Fn(
	app:&tauri::App,

	app_state:&Arc<ApplicationState>,
) -> tokio::task::JoinHandle<()> {
	// -------------------------------------------------------------------------
	// Unified core: every flavor compiles the window, server and embedded
	// capabilities, so the runtime route adapter decides which userdata
	// directories this flavor creates. The route predicates mirror the former
	// per-preset compile selection exactly.
	// -------------------------------------------------------------------------
	let Active_Route = crate::Route::Resolution::Active::Fn();

	let Opens_Window =
		crate::Route::Branch::Predicate::Opens_Window::Fn(&Active_Route);

	let Ensures_Application_Directories = Opens_Window
		|| crate::Route::Branch::Predicate::Server_Branch::Fn(&Active_Route)
		|| crate::Route::Branch::Predicate::Embedded_Branch::Fn(&Active_Route);

	// -------------------------------------------------------------------------
	// [Backend] [Dirs] Ensure userdata directories exist
	//
	// The cheap, order-sensitive pieces stay synchronous (path-root statics
	// the IPC handlers read, memento hydration the first `storage:getItems`
	// depends on). The 14 `create_dir_all` calls, default-file writes, and
	// the settings.json trust-key injection move to the blocking pool;
	// PostSetup awaits `DirsReady` before its first configuration merge so
	// the trust key is always present when settings.json is read.
	// -------------------------------------------------------------------------
	let PathResolver = app.path();

	let AppDataDir =
		crate::IPC::WindServiceHandlers::Shared::Utilities::Path::UserdataDir::Resolve::Fn(
			app.handle(),
		)
		.unwrap_or_default();

	// Same path InitializationData publishes as `logsPath`
	// (`<app_data_dir>/logs/<session stamp>`): the workbench writes and
	// stats under it, so the created `window1` dir must live there, not in
	// Tauri's `app_log_dir()`. Only the window route creates `window1`.
	let LogDir = AppDataDir
		.join(Common::Profile::Layout::Runtime::LogsDirectory::Const)
		.join(crate::IPC::DevLog::SessionTimestamp::Fn());

	let HomeDir = M!(PathResolver.home_dir() |> Default);

	// Set the canonical userdata base so WindServiceHandlers resolves
	// /User/... paths to the real Tauri app_data_dir (not hardcoded
	// "FIDDEE").
	crate::IPC::WindServiceHandlers::Shared::Utilities::Path::UserdataDir::Set::Fn(
		M!(AppDataDir |> Lossy),
	);

	// Set the real filesystem root for /Static/Application/ path mapping.
	// In dev mode, Tauri serves from ../Sky/Target relative to Mountain.
	// Tauri's resource_dir gives us the frontendDist path.
	// Resolve Sky/Target via Tauri first; fall back to executable-
	// relative bundle and monorepo layouts so raw-binary launches
	// (e.g. running `Target/release/<bin>` directly from a terminal)
	// still resolve `STATIC_APPLICATION_ROOT` correctly. Without this
	// fallback, release binaries launched outside `.app` had an
	// empty static root, causing extension-contributed icons served
	// via `vscode-file://` to 404 (GitLens / Roo / Claude side bar
	// icons missing).
	let SkyTargetDir = super::DevSkyTargetDir::Fn().unwrap_or_else(|| {
		PathResolver
			.resource_dir()
			.ok()
			.filter(|P| !P.as_os_str().is_empty() && P.exists())
			.unwrap_or_else(|| {
				let ExeParent = M!(std::env::current_exe()
					.ok()
					.and_then(|Exe| Exe.parent().map(|P| P.to_path_buf()))
					|> Default);

				// `.app/Contents/MacOS/<bin>` → `Contents/Resources/`
				let BundleResources = ExeParent.join("../Resources");

				if BundleResources.exists() {
					return BundleResources;
				}

				// Monorepo layout:
				// `Element/Mountain/Target/<profile>/<bin>` → `Element/Sky/
				// Target/`. Used by both debug runs and raw-
				// release launches from inside the repo.
				let RepoSky = ExeParent.join("../../../Sky/Target");

				if RepoSky.exists() {
					return RepoSky;
				}

				// Last resort: alongside the binary. A broken bundle layout
				// then surfaces as visible "asset not found" 404s instead
				// of silent empty-string joins.
				ExeParent
			})
	});

	crate::IPC::WindServiceHandlers::Shared::Utilities::Path::ApplicationRoot::Set::Fn(
		M!(SkyTargetDir |> Lossy),
	);

	dev_log!(
		"lifecycle",
		"[Lifecycle] [Dirs] Static application root: {}",
		SkyTargetDir.display()
	);

	// Set GlobalMementoPath now that we know the real Tauri app data dir
	let GlobalMementoFile = AppDataDir
		.join(Common::Domain::Profile::Layout::File::GlobalStateFile::Const);

	super::super::super::Support::Memento::Fn(app_state, &GlobalMementoFile);

	// Boot-time workspace memento wiring for a workspace seeded before setup
	// (initial folders from the command line): publish its path and hydrate
	// synchronously, analogous to the global memento above. An empty window
	// resolves `NO_WORKSPACE` and keeps `WorkSpaceMementoPath` as `None`
	// until `Workspaces::EnterWorkSpace` publishes it.
	let _ = super::super::super::Support::MementoWorkSpace::Boot(
		app_state,
		&AppDataDir,
	);

	Hosted::Execution::Spawn::Tauri_Blocking(Hosted::Execution::Lane::ExecutionLane::Background, move || {
		// Every directory VS Code may stat or readdir during startup.
		// The app-data layout is owned by `Common::Profile::Layout`;
		// route-specific directories are feature-gated so a Server-only
		// or headless build never creates window/app-shell paths.
		let mut Dirs:Vec<std::path::PathBuf> =
			Common::Domain::Profile::Layout::Table::Dirs::Const
				.iter()
				.map(|Each| AppDataDir.join(Each))
				.collect();

		// Log directories - VS Code stats {logsPath}/window1/output_{ts}
		if Opens_Window {
			Dirs.push(LogDir.join("window1"));
		}

		// System extensions directory - VS Code scans
		// appRoot/../extensions which resolves to
		// /Static/Application/extensions (mapped to Sky Target).
		if Ensures_Application_Directories {
			Dirs.push(SkyTargetDir.join(
				crate::ResourcePath::Frontend::Static_Application_Extensions,
			));
		}

		// Agent directories VS Code probes for (create to avoid stat
		// errors). The paths come from Rest's `promptLocations` fact,
		// reflected into `Generated/Rest/AgentDirectories.rs` by the build;
		// the policy and toggles live in `Common::Agent::Directory`.
		if Ensures_Application_Directories {
			for Entry in crate::AgentDirectories::Creatable() {
				Dirs.push(HomeDir.join(Entry.Path));
			}
		}

		for Directory in &Dirs {
			match std::fs::create_dir_all(Directory) {
				Err(Error) => {
					dev_log!(
						"lifecycle",
						"warn: [Lifecycle] [Dirs] Failed to create {}: {}",
						Directory.display(),
						Error
					);
				},

				Ok(_) => {},
			}
		}

		// Default empty files VS Code reads on startup
		for (Path, DefaultContent) in
			Common::Domain::Profile::Layout::Table::Files::Const
		{
			let FilePath = AppDataDir.join(Path);

			if !FilePath.exists() {
				if let Err(Error) = std::fs::write(&FilePath, DefaultContent) {
					dev_log!(
						"lifecycle",
						"warn: [Lifecycle] [Dirs] Failed to write {}: {}",
						FilePath.display(),
						Error
					);
				}
			}
		}

		// Ensure `security.workspace.trust.enabled: false` and the upstream
		// AI-disable setting live in User/settings.json.
		// Without the trust key, opening the Land repo as a
		// workspace triggers VS Code's workspace-trust gate: built-in
		// extensions whose `location` is inside the picked folder are
		// marked `DisabledByTrustRequirement` (see
		// `extensionEnablementService.ts:549`). Since our built-ins ship
		// under `Element/Sky/Target/Static/Application/extensions/` -
		// which IS inside the repo - any user picking the repo as a
		// workspace hits this filter for every extension. Disabling the
		// trust system wholesale is the correct Land-level policy; we're
		// a personal editor, not a multi-user sandbox. Users can opt
		// back in by flipping this key in their User/settings.json.
		//
		// Land ships no chat model backend or chat agent extension, so built-in
		// AI features are explicitly disabled and hidden through the upstream
		// setting derived from the upstream `ChatAIDisabledSettingId` constant
		// in the generated ConfigurationModel. The key is never hard-coded: a
		// VS Code version that lacks or renames the symbol yields an
		// Unsupported compatibility decision and the injection is skipped. A
		// user who supplies their own model provider can opt in by setting it
		// to false in User/settings.json; an existing explicit value is never
		// overwritten.
		{
			let SettingsPath = AppDataDir.join(
				Common::Domain::Profile::Layout::File::SettingsFile::Const,
			);

			let Current = std::fs::read_to_string(&SettingsPath)
				.unwrap_or_else(|_| "{}".to_string());

			let TrustKey =
				Common::Domain::Profile::Layout::File::TrustSettingKey::Const;

			let AIDisabledKey =
				match crate::Generated_ConfigurationModel::Resolve_Setting(
					"ChatAIDisabledSettingId",
				) {
					crate::Generated_ConfigurationModel::Setting_Decision::Supported(
						Key,
					) => Some(Key),

					crate::Generated_ConfigurationModel::Setting_Decision::Unsupported(
						_,
					) => None,
				};

			if AIDisabledKey.is_none() {
				dev_log!(
					"lifecycle",
					"[Lifecycle] [Dirs] ChatAIDisabledSettingId is absent or renamed in this upstream version; skipping its settings policy injection"
				);
			}

			if !Current.contains(&format!("\"{TrustKey}\""))
				|| AIDisabledKey
					.map(|Key| !Current.contains(&format!("\"{Key}\"")))
					.unwrap_or(false)
			{
				// Settings files are JSONC: comments and trailing commas are
				// valid in the editor, so plain `serde_json` would reject the
				// file and skip the trust policy injection after a saved
				// settings edit. Strip JSONC syntax first; an empty file seeds
				// a fresh object, while a genuinely malformed file is left
				// untouched.
				let Clean = crate::Environment::Runtime::DebugProvider::StartDebugging::StripJSONC::Fn(&Current);

				let Parsed =
					match serde_json::from_str::<serde_json::Value>(&Clean) {
						Ok(Parsed) => Some(Parsed),

						Err(_) if Current.trim().is_empty() => {
							Some(serde_json::json!({}))
						},

						Err(_) => None,
					};

				if let Some(mut Parsed) = Parsed {
					if !Parsed.is_object() {
						Parsed = serde_json::json!({});
					}

					let mut Changed = false;

					if let Some(Obj) = Parsed.as_object_mut() {
						if !Obj.contains_key(TrustKey) {
							Obj.insert(
								TrustKey.to_string(),
								serde_json::Value::Bool(false),
							);

							Changed = true;
						}

						if let Some(AIDisabledKey) = AIDisabledKey {
							if !Obj.contains_key(AIDisabledKey) {
								Obj.insert(
									AIDisabledKey.to_string(),
									serde_json::Value::Bool(true),
								);

								Changed = true;
							}
						}
					}

					if Changed {
						if let Ok(Serialized) =
							serde_json::to_string_pretty(&Parsed)
						{
							if let Err(Why) =
								std::fs::write(&SettingsPath, Serialized)
							{
								dev_log!(
									"lifecycle",
									"[Lifecycle] [Dirs] Failed to write {}: {Why}",
									SettingsPath.display()
								);
							} else {
								dev_log!(
									"lifecycle",
									"[Lifecycle] [Dirs] Injected default settings policy into {}",
									SettingsPath.display()
								);
							}
						}
					}
				}
			}
		}

		dev_log!(
			"lifecycle",
			"[Lifecycle] [Dirs] Userdata directories ensured at {}",
			AppDataDir.display()
		);
	})
}

use std::sync::Arc;

use tauri::Manager;

use crate::{
	ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState,
	dev_log,
};
