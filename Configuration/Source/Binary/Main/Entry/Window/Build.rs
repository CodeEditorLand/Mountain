//! # LibraryMountain::Binary::Main::Entry::Window: Tauri builder, schemes and invoke handler
//!
//! ## Contract
//!
//! - `Fn(Prepared) -> Option<tauri::App>`: resolves the log level, builds the
//!   Tauri builder with the logging and conditional localhost plugins, manages
//!   the shared state, installs the setup hook (`Setup::Fn`), registers the
//!   `fcd` / `vscode-*` URI scheme protocols, adds the dialog and fs plugins,
//!   registers the opt-in `TauriUpdater` updater plugin (which reads the
//!   `plugins.updater` config projected from `binary.updater`), registers the
//!   invoke handler wrapped by `TauriInvokeGate::Fn` (the
//!   generated static allowlist gate in front of Tauri's ACL-authorised
//!   dispatch) and builds the application.
//! - `MountainChannelFrame::MountainChannelFrameCommand`: Tauri command
//!   delegating to
//!   `IPC::ChannelServer::Dispatch::Command::MountainChannelFrame` when
//!   `RouteIPC` is compiled, or returning an explicit error when it is off.
//! - Refuses a Tauri build failure by logging and returning `None` (mechanism:
//!   `M!` on `Take_Ok`).
//!
//! ## Limits
//!
//! - Does not run the setup hook body (`Setup`) or the event loop (`Run`).

/// Builds the Tauri application from the prepared boot state.
pub fn Fn(
	Prepared:super::super::State::Prepared::StatePrepared,
) -> Option<tauri::App> {

	// ---------------------------------------------------------------------
	// [Boot] [Logging] Log level resolution (using LogLevel module)
	// ---------------------------------------------------------------------
	let log_level = ResolveLogLevel();

	// ---------------------------------------------------------------------
	// [Boot] [Tauri] Builder setup (using TauriBuild module)
	// ---------------------------------------------------------------------
	let mut Builder = WithUpdaterPlugin(WithFSPlugin(
		TauriBuild().plugin(LoggingPluginFn(log_level)),
	));

	if crate::Route::Branch::Predicate::Uses_Localhost::Fn(&Prepared.Route) {
		Builder = Builder.plugin(LocalhostPluginFn(Prepared.ServerPort));
	} else {
		dev_log!(
			"lifecycle",

			"[Boot] [Route] LocalhostPlugin SKIPPED for {} (Workbench={})",

			Prepared.Route.Route,

			crate::Route::Dimension::Workbench::As_Str::Fn(
				Prepared.Route.Workbench
			)
		);
	}

	let Built = Builder
		.manage(Prepared.AppStateArc.clone())
		.setup({
			let LocalhostURL = Prepared.LocalhostURL.clone();

			let ServerPortForClosure = Prepared.ServerPort;

			let RouteForClosure = Prepared.Route.clone();

			let SchedulerForClosure = Prepared.Scheduler.clone();

			let AppStateArcForClosure = Prepared.AppStateArc.clone();

			move |app:&mut App| {
				super::super::Setup::Fn(
					app,

					LocalhostURL,

					ServerPortForClosure,

					RouteForClosure,

					SchedulerForClosure,

					AppStateArcForClosure,
				)
			}
		})
		.register_asynchronous_uri_scheme_protocol(Common::Generated::URISchemeRegistry::Fcd, |_ctx, request, responder| {
			// The land:// router forwards uncached requests to a loopback HTTP
			// service, so it must never run on the WebView2 UI thread: a cache
			// miss would stall the event loop for the whole upstream round-trip.
			// Tauri's bounded blocking pool answers through the responder and
			// re-posts to the UI thread, like the vscode-* schemes below.
			Hosted::Execution::Spawn::Tauri_Blocking(Hosted::Execution::Lane::ExecutionLane::Background, move || {
				responder.respond(crate::Binary::Build::Builder::Scheme::Entry::LandSchemeHandler::Fn(&request));
			});
		})
		.register_asynchronous_uri_scheme_protocol(Common::Generated::URISchemeRegistry::VSCodeFile, |ctx, request, responder| {
			// VS Code Electron workbench uses vscode-file:// to load assets.
			// Maps to embedded frontend assets from Sky/Target.
			let AppHandle = ctx.app_handle().clone();

			// Blocking-pool task instead of a per-request OS thread:
			// the handler body is synchronous (mmap-cache hit) but
			// falls back to blocking disk IO on a cache miss, so the
			// dedicated blocking pool is the right home. Saves the
			// ~100µs thread-spawn cost x 800+ requests at boot.
			Hosted::Execution::Spawn::Tauri_Blocking(Hosted::Execution::Lane::ExecutionLane::Background, move || {

				responder.respond(crate::Binary::Build::Builder::Scheme::Entry::VSCodeFileSchemeHandler::Fn(&AppHandle, &request));
			});
		})
		.register_asynchronous_uri_scheme_protocol(Common::Generated::URISchemeRegistry::VSCodeWebview, |ctx, request, responder| {
			// VS Code's `WebviewElement` wraps every extension webview in
			// an iframe whose `src` is
			// `vscode-webview://<authority>/index.html?...`.
			// Without this handler the iframe stays blank and every
			// extension that uses `webviewView` / `WebviewPanel` /
			// `CustomEditor` (Roo Code, Claude, GitLens, custom editors)
			// is dead. The handler serves the three-file `pre/`
			// directory (`index.html`, `service-worker.js`, `fake.html`);
			// extension HTML itself comes through later via the workbench's
			// `swMessage` postMessage channel, not this scheme.
			let AppHandle = ctx.app_handle().clone();

			// Blocking pool (sync body, disk IO on miss) - see the
			// vscode-file handler above.
			Hosted::Execution::Spawn::Tauri_Blocking(Hosted::Execution::Lane::ExecutionLane::Background, move || {

				responder.respond(crate::Binary::Build::Builder::Scheme::Entry::VSCodeWebviewSchemeHandler::Fn(&AppHandle, &request));
			});
		})
		.register_asynchronous_uri_scheme_protocol(Common::Generated::URISchemeRegistry::VSCodeWebviewResource, |ctx, request, responder| {
			// `vscode-webview-resource://<auth>/<path>` is the URI shape
			// stock VS Code emits from `webview.asWebviewUri(...)`. The
			// service worker inside `pre/index.html` would normally
			// intercept these and proxy through the host. Land disables
			// that SW because WKWebView refuses SW registration on the
			// `vscode-webview://` custom protocol; instead we register
			// this scheme directly so any extension that hard-codes
			// the URI form (or didn't go through Cocoon's `asWebviewUri`
			// rewrite) still resolves. Strip the `<auth>` and forward
			// the path to `VSCodeFileSchemeHandler` by rewriting the
			// URI to `vscode-file://vscode-app/<path>`.
			let AppHandle = ctx.app_handle().clone();

			// Blocking pool (sync body, disk IO on miss) - see the
			// vscode-file handler above.
			Hosted::Execution::Spawn::Tauri_Blocking(Hosted::Execution::Lane::ExecutionLane::Background, move || {
				let Original = request.uri().to_string();

				let RewrittenURI = match Original.strip_prefix("vscode-webview-resource://") {
					Some(After) => {

						format!("vscode-file://vscode-app{}", After.find('/').map(|I| &After[I..]).unwrap_or("/"))
					},
					None => "vscode-file://vscode-app/".to_string(),
				};

				dev_log!(
					"scheme-assets",

					"[LandFix:VSCodeWebviewResource] {} -> {}",

					Original,

					RewrittenURI
				);

				let mut Builder = tauri::http::request::Request::builder().uri(&RewrittenURI);

				for (Name, Value) in request.headers().iter() {
					Builder = Builder.header(Name, Value);
				}



				responder.respond(crate::Binary::Build::Builder::Scheme::Entry::VSCodeFileSchemeHandler::Fn(&AppHandle, &Builder
					.method(request.method().clone())
					.body(request.body().clone())
					.unwrap_or_else(|_| request.clone())));
			});
		})
		.register_asynchronous_uri_scheme_protocol(Common::Generated::URISchemeRegistry::VSCodeResource, |ctx, request, responder| {
			// Legacy stock-VS Code resource scheme. Same handling as
			// `vscode-webview-resource` - rewrite to `vscode-file://`
			// and dispatch through the existing file handler.
			let AppHandle = ctx.app_handle().clone();

			// Blocking pool (sync body, disk IO on miss) - see the
			// vscode-file handler above.
			Hosted::Execution::Spawn::Tauri_Blocking(Hosted::Execution::Lane::ExecutionLane::Background, move || {
				let Original = request.uri().to_string();

				let RewrittenURI = match Original.strip_prefix("vscode-resource://") {
					Some(After) => {

						format!("vscode-file://vscode-app{}", After.find('/').map(|I| &After[I..]).unwrap_or("/"))
					},
					None => "vscode-file://vscode-app/".to_string(),
				};

				dev_log!("scheme-assets", "[LandFix:VSCodeResource] {} -> {}", Original, RewrittenURI);

				let mut Builder = tauri::http::request::Request::builder().uri(&RewrittenURI);

				for (Name, Value) in request.headers().iter() {
					Builder = Builder.header(Name, Value);
				}



				responder.respond(crate::Binary::Build::Builder::Scheme::Entry::VSCodeFileSchemeHandler::Fn(&AppHandle, &Builder
					.method(request.method().clone())
					.body(request.body().clone())
					.unwrap_or_else(|_| request.clone())));
			});
		})
		.plugin(tauri_plugin_dialog::init())
		.invoke_handler(crate::Binary::Main::Entry::TauriInvokeGate::Fn(tauri::generate_handler![
			crate::Binary::Host::Tray::SwitchTrayIcon::SwitchTrayIcon,

			crate::Binary::IPC::Configuration::WorkbenchConfigurationCommand::MountainGetWorkbenchConfiguration,

			crate::Command::TreeView::GetTreeViewChildren::GetTreeViewChildren,

			crate::Command::LanguageFeature::Commands::MountainProvideHover::MountainProvideHover,

			crate::Command::LanguageFeature::Commands::MountainProvideCompletions::MountainProvideCompletions,

			crate::Command::LanguageFeature::Commands::MountainProvideDefinition::MountainProvideDefinition,

			crate::Command::LanguageFeature::Commands::MountainProvideReferences::MountainProvideReferences,

			crate::Command::SourceControlManagement::Status::GetAllSourceControlManagementState::GetAllSourceControlManagementState,

			crate::Command::SourceControlManagement::Status::GetSCMResourceChanges::GetSCMResourceChanges,

			crate::Command::SourceControlManagement::Status::GetSCMRepositoryStatus::GetSCMRepositoryStatus,

			crate::Command::SourceControlManagement::Status::GetSCMChangedFiles::GetSCMChangedFiles,

			crate::Command::SourceControlManagement::Repository::DiscoverSCMRepositories::DiscoverSCMRepositories,

			crate::Command::SourceControlManagement::History::GetSCMTags::GetSCMTags,

			crate::Command::SourceControlManagement::History::GetSCMStashes::GetSCMStashes,

			crate::Command::SourceControlManagement::History::GetSCMBlame::GetSCMBlame,

			crate::Command::SourceControlManagement::Repository::GetSCMSubmodules::GetSCMSubmodules,

			crate::Command::SourceControlManagement::Repository::GetSCMLfsFiles::GetSCMLfsFiles,

			crate::Command::SourceControlManagement::Status::GetSCMConflicts::GetSCMConflicts,

			crate::Command::SourceControlManagement::Actions::ExecuteSCMCommand::ExecuteSCMCommand,

			crate::Command::SourceControlManagement::Repository::GetSCMBranches::GetSCMBranches,

			crate::Command::SourceControlManagement::Actions::CheckoutSCMBranch::CheckoutSCMBranch,

			crate::Command::SourceControlManagement::History::GetSCMCommitHistory::GetSCMCommitHistory,

			crate::Command::SourceControlManagement::Actions::StageSCMResource::StageSCMResource,

			crate::Command::Keybinding::GetResolvedKeybinding::GetResolvedKeybinding,

			crate::Command::Keybinding::GetUserKeybindings::GetUserKeybindings,

			crate::Command::Keybinding::RegisterExtensionKeybindings::RegisterExtensionKeybindings,

			crate::Command::Keybinding::UnregisterExtensionKeybindings::UnregisterExtensionKeybindings,

			crate::Command::Keybinding::CheckKeybindingConflicts::CheckKeybindingConflicts,

			crate::Track::FrontendCommand::DispatchFrontendCommand::DispatchFrontendCommand,

			crate::Track::UIRequest::ResolveUIRequest::ResolveUIRequest,

			crate::Track::Webview::MountainWebviewPostMessageFromGuest::MountainWebviewPostMessageFromGuest,

			crate::Binary::IPC::Message::MessageReceiveCommand::MountainIPCReceiveMessage,

			crate::Binary::IPC::Status::StatusGetCommand::MountainIPCGetStatus,

			crate::Binary::IPC::Message::InvokeCommand::MountainIPCInvoke,

			#[cfg(feature = "DebugREPL")]
			crate::Binary::Host::DebugREPL::ResultCommand::DebugREPLResult,

			crate::Binary::IPC::Configuration::WindConfigurationCommand::MountainGetWindDesktopConfiguration,

			crate::Binary::IPC::Configuration::ConfigurationUpdateCommand::MountainUpdateConfigurationFromWind,

			crate::Binary::IPC::Configuration::ConfigurationSyncCommand::MountainSynchronizeConfiguration,

			crate::Binary::IPC::Configuration::ConfigurationStatusCommand::MountainGetConfigurationStatus,

			crate::Binary::IPC::Status::IPCStatusCommand::MountainGetIPCStatus,

			crate::Binary::IPC::Status::IPCStatusHistoryCommand::MountainGetIPCStatusHistory,

			crate::Binary::IPC::Status::IPCStatusReportingStartCommand::MountainStartIPCStatusReporting,

			crate::Binary::IPC::Status::PerformanceStatsCommand::MountainGetPerformanceStats,

			crate::Binary::IPC::Status::CacheStatsCommand::MountainGetCacheStats,

			crate::Binary::IPC::Message::CollaborationSessionCommand::MountainCreateCollaborationSession::MountainCreateCollaborationSession,

			crate::Binary::IPC::Message::CollaborationSessionCommand::MountainGetCollaborationSessions::MountainGetCollaborationSessions,

			crate::Binary::IPC::Message::DocumentSyncCommand::MountainAddDocumentForSync::MountainAddDocumentForSync,

			crate::Binary::IPC::Message::DocumentSyncCommand::MountainGetSyncStatus::MountainGetSyncStatus,

			crate::Binary::IPC::Message::UpdateSubscriptionCommand::MountainSubscribeToUpdates,

			crate::Binary::IPC::Configuration::ConfigurationDataCommand::GetConfigurationData::GetConfigurationData,

			crate::Binary::IPC::Configuration::ConfigurationDataCommand::SaveConfigurationData::SaveConfigurationData,

			crate::Binary::IPC::Workspace::WorkSpaceFolderCommand::MountainWorkSpaceOpenFolder::MountainWorkSpaceOpenFolder,

			crate::Binary::IPC::Workspace::WorkSpaceFolderCommand::MountainWorkSpaceListFolders::MountainWorkSpaceListFolders,

			crate::Binary::IPC::Workspace::WorkSpaceFolderCommand::MountainWorkSpaceCloseAllFolders::MountainWorkSpaceCloseAllFolders,

			#[cfg(feature = "MistDNS")]
			crate::Binary::Build::Support::DNSCommands::Command::Server::dns_get_server_info,

			#[cfg(feature = "MistDNS")]
			crate::Binary::Build::Support::DNSCommands::Command::Zone::dns_get_zone_info,

			#[cfg(feature = "MistDNS")]
			crate::Binary::Build::Support::DNSCommands::Command::Allowlist::dns_get_forward_allowlist,

			#[cfg(feature = "MistDNS")]
			crate::Binary::Build::Support::DNSCommands::Command::Status::dns_get_health_status,

			#[cfg(feature = "MistDNS")]
			crate::Binary::Build::Support::DNSCommands::Command::Resolve::dns_resolve,

			#[cfg(feature = "MistDNS")]
			crate::Binary::Build::Support::DNSCommands::Command::Test::dns_test_resolution,

			#[cfg(feature = "MistDNS")]
			crate::Binary::Build::Support::DNSCommands::Command::Health::dns_health_check,

			// Process commands (direct Tauri invoke from ProcessPolyfill)
			crate::Binary::IPC::Process::ProcessCommand::Path::process_get_exec_path,

			crate::Binary::IPC::Process::ProcessCommand::Platform::process_get_platform,

			crate::Binary::IPC::Process::ProcessCommand::Architecture::process_get_arch,

			crate::Binary::IPC::Process::ProcessCommand::Process::process_get_pid,

			crate::Binary::IPC::Process::ProcessCommand::Environment::process_get_shell_env,

			crate::Binary::IPC::Process::ProcessCommand::Memory::process_get_memory_info,

			// Health check commands (direct Tauri invoke from SharedProcessProxy)
			crate::Binary::IPC::Process::HealthCommand::ExtensionHost::cocoon_extension_host_health,

			crate::Binary::IPC::Process::HealthCommand::Search::cocoon_search_service_health,

			crate::Binary::IPC::Process::HealthCommand::Debug::cocoon_debug_service_health,

			crate::Binary::IPC::Process::HealthCommand::Process::shared_process_service_health,

			crate::Binary::IPC::Workspace::RenderDevLogCommand::RenderDevLog,

			// Vine notification broadcast
			// subscription. `vine_subscribe_notifications` opens a
			// Tauri Channel that drains the process-wide
			// `Vine::Client` broadcast into the webview; Effect-TS
			// `VineNotificationsLive` Layer wraps it as a
			// `Stream<NotificationFrame>`. `vine_subscriber_count`
			// is a diagnostic for verifying registrations didn't
			// leak across reloads.
			crate::Binary::IPC::Workspace::VineSubscribeCommand::VineSubscribeNotifications::vine_subscribe_notifications,

			crate::Binary::IPC::Workspace::VineSubscribeCommand::VineSubscriberCount::vine_subscriber_count,

			// Tree-view commands (item, expansion/selection, persistence,
			// refresh and reveal) that were defined but never registered.
			crate::Command::TreeView::GetTreeViewItem::GetTreeViewItem,

			crate::Command::TreeView::OnTreeViewExpansionChanged::OnTreeViewExpansionChanged,

			crate::Command::TreeView::OnTreeViewSelectionChanged::OnTreeViewSelectionChanged,

			crate::Command::TreeView::PersistTreeView::PersistTreeView,

			crate::Command::TreeView::RefreshTreeView::RefreshTreeView,

			crate::Command::TreeView::RestoreTreeView::RestoreTreeView,

			crate::Command::TreeView::RevealTreeViewItem::RevealTreeViewItem,

			// Language-feature commands: code actions and document
			// highlights.
			crate::Command::LanguageFeature::Commands::MountainProvideCodeActions::MountainProvideCodeActions,

			crate::Command::LanguageFeature::Commands::MountainProvideDocumentHighlights::MountainProvideDocumentHighlights,

			// Configuration bridge commands.
			crate::IPC::ConfigurationBridge::Commands::GetConfigurationData::get_configuration_data,

			crate::IPC::ConfigurationBridge::Commands::SaveConfigurationData::save_configuration_data,

			crate::IPC::ConfigurationBridge::Commands::MountainGetConfigurationStatus::mountain_get_configuration_status,

			crate::IPC::ConfigurationBridge::Commands::MountainGetWindDesktopConfiguration::mountain_get_wind_desktop_configuration,

			crate::IPC::ConfigurationBridge::Commands::MountainSynchronizeConfiguration::mountain_synchronize_configuration,

			crate::IPC::ConfigurationBridge::Commands::MountainUpdateConfigurationFromWind::mountain_update_configuration_from_wind,

			// Wind advanced-sync commands.
			crate::IPC::WindAdvancedSync::Commands::MountainAddDocumentForSync::mountain_add_document_for_sync,

			crate::IPC::WindAdvancedSync::Commands::MountainGetSyncStatus::mountain_get_sync_status,

			crate::IPC::WindAdvancedSync::Commands::MountainSubscribeToUpdates::mountain_subscribe_to_updates,

			// Tauri IPC server status commands.
			crate::IPC::TauriIPCServer::Server::MountainIPCGetStatus::mountain_ipc_get_status,

			crate::IPC::TauriIPCServer::Server::MountainIPCReceiveMessage::mountain_ipc_receive_message,

			super::MountainChannelFrame::MountainChannelFrameCommand,

			// Status-reporter commands.
			crate::IPC::StatusReporter::Command::AttemptRecovery::mountain_attempt_recovery,

			crate::IPC::StatusReporter::Command::ComprehensiveStatus::mountain_get_comprehensive_status,

			crate::IPC::StatusReporter::Command::DiscoverServices::mountain_discover_services,

			crate::IPC::StatusReporter::Command::HealthCheck::mountain_perform_health_check,

			crate::IPC::StatusReporter::Command::HealthStatus::mountain_get_health_status,

			crate::IPC::StatusReporter::Command::History::mountain_get_ipc_status_history,

			crate::IPC::StatusReporter::Command::PerformanceMetrics::mountain_get_performance_metrics,

			crate::IPC::StatusReporter::Command::ServiceInfo::mountain_get_service_info,

			crate::IPC::StatusReporter::Command::ServiceRegistry::mountain_get_service_registry,

			crate::IPC::StatusReporter::Command::Start::Discovery::mountain_start_service_discovery,

			crate::IPC::StatusReporter::Command::Start::Report::mountain_start_ipc_status_reporting,

			crate::IPC::StatusReporter::Command::Status::mountain_get_ipc_status,

			// Advanced-feature commands.
			crate::IPC::AdvancedFeatures::Create::mountain_create_collaboration_session,

			crate::IPC::AdvancedFeatures::Cache::mountain_get_cache_stats,

			crate::IPC::AdvancedFeatures::Sessions::mountain_get_collaboration_sessions,

			crate::IPC::AdvancedFeatures::Performance::mountain_get_performance_stats,
		]))
		.build(tauri::generate_context!());

	Some(M!(Take_Ok(Built, App, Error, {
		dev_log!(
			"lifecycle",

			"error: [Boot] [Tauri] Failed to build application: {}",

			Error
		);

		return None;
	})))
}

use tauri::App;

/// Registers `tauri-plugin-fs` only when the `PluginFS` feature is on.
///
/// Land's dialogs use `tauri_plugin_dialog`'s Rust-side `DialogExt`; no
/// frontend code invokes `plugin:fs|*`, and without a capability those
/// plugin commands are ACL-denied regardless. Leaving the plugin
/// unregistered lets LTO drop its invoke dispatcher and command wrappers
/// from the release binary. `tauri-plugin-fs` itself stays linked through
/// `tauri-plugin-dialog` for `FilePath`/scope types.
#[cfg(feature = "PluginFS")]
fn WithFSPlugin<R:tauri::Runtime>(
	Builder:tauri::Builder<R>,
) -> tauri::Builder<R> {

	Builder.plugin(tauri_plugin_fs::init())
}

/// No-op when `PluginFS` is off (the default).
#[cfg(not(feature = "PluginFS"))]
fn WithFSPlugin<R:tauri::Runtime>(
	Builder:tauri::Builder<R>,
) -> tauri::Builder<R> {

	Builder
}

/// Registers `tauri-plugin-updater` only when the `TauriUpdater` feature is on.
///
/// The plugin consumes the `plugins.updater` configuration Maintain's
/// `TauriConfigOverride` emits from the single `binary.updater` owner in
/// `.vscode/land-config.json`. The workbench calls Mountain's `update:*` IPC
/// handlers, not `plugin:updater|*`, so no capability grants updater commands
/// to the frontend; those commands stay ACL-denied. Off by default until the
/// offline cargo registry carries `minisign-verify` and `osakit`.
#[cfg(feature = "TauriUpdater")]
fn WithUpdaterPlugin<R:tauri::Runtime>(
	Builder:tauri::Builder<R>,
) -> tauri::Builder<R> {

	Builder.plugin(tauri_plugin_updater::Builder::new().build())
}

/// No-op when `TauriUpdater` is off (the default).
#[cfg(not(feature = "TauriUpdater"))]
fn WithUpdaterPlugin<R:tauri::Runtime>(
	Builder:tauri::Builder<R>,
) -> tauri::Builder<R> {

	Builder
}

use crate::{
	Binary::{
		Build::Builder::{
			LocalhostPlugin::LocalhostPlugin::Fn as LocalhostPluginFn,
			LoggingPlugin::LoggingPlugin::Fn as LoggingPluginFn,
			TauriBuild::TauriBuild,
		},
		Initialize::LogLevel::Resolve::Fn as ResolveLogLevel,
	},
	dev_log,
};
