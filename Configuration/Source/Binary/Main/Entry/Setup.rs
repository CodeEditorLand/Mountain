//! # LibraryMountain::Binary::Main::Entry::Setup: Tauri setup hook body
//!
//! ## Contract
//!
//! - `Fn(App, LocalhostURL, ServerPort, Route, scheduler, app_state) ->
//!   Result<(), Box<dyn Error>>`: initializes the service registry and
//!   registers the `land://` services, manages the R5 `ChannelServer` state
//!   when routed, starts the DNS server on the generated
//!   `Common::Generated::Endpoint::MistDNS_DefaultPort` (`5380`, ephemeral
//!   fallback; only with the `MistDNS` feature and `MistDNS=Enabled`) and the
//!   Mist WebSocket transport reusing
//!   `Common::Generated::Endpoint::MountainDebugREPL_DefaultAddress` (`5051`;
//!   only with the `MistWebSocket` feature and `TierWebSocket=Mist`), then
//!   calls `AppLifecycleSetup`.
//! - Refuses a setup failure by logging it and returning `Ok(())` (mechanism:
//!   `match` on `AppLifecycleSetup`).
//!
//! ## Limits
//!
//! - Does not build the Tauri app (`Window`) or run the event loop (`Run`).
//! - Does not run the Tauri security drift check: `RunEvent::Ready` in
//!   `Binary::Main::Entry::Run::Fn` runs it once through the deferred
//!   diagnostics so it never delays window setup.
//!
//! Because: the setup hook must register services and start background
//! transports before the first window navigation.

/// Runs the Tauri setup hook body for the built application.
pub fn Fn(
	app: &mut App,

	LocalhostURL: String,

	ServerPort: u16,

	Route: crate::Route::Record::RouteRecordRow,

	scheduler: Arc<Scheduler>,

	app_state: SharedApplicationState,
) -> Result<(), Box<dyn std::error::Error>> {
	dev_log!("lifecycle", "[Lifecycle] [Setup] Setup hook started.");

	dev_log!("lifecycle", "[Lifecycle] [Setup] LocalhostURL={}", LocalhostURL);

	// ---------------------------------------------------------
	// [Service Registry] Initialize service registry for
	// land:// routing
	// ---------------------------------------------------------
	dev_log!(
		"lifecycle",
		"[Lifecycle] [Setup] Initializing ServiceRegistry for land:// scheme..."
	);

	let service_registry = ServiceRegistryFn::new();

	InitServiceRegistry::Fn(service_registry.clone());

	// ---------------------------------------------------------
	// [Service Registry] Register local HTTP services
	// ---------------------------------------------------------
	// Register the main code editor service
	dev_log!(
		"lifecycle",
		"[Lifecycle] [Setup] Registering code.editor.land service on port {}",
		ServerPort
	);

	RegisterLandService::Fn("code.editor.land", ServerPort);

	// Register API editor service (same port for now, can be
	// separate later)
	RegisterLandService::Fn("api.editor.land", ServerPort);

	// Register assets editor service (same port for now, can be
	// separate later)
	RegisterLandService::Fn("assets.editor.land", ServerPort);

	// Make the registry available as managed state for Tauri
	// commands
	app.manage(service_registry);

	// ---------------------------------------------------------
	// [IPC] [ChannelServer] R5 vanilla ChannelServer state
	// ---------------------------------------------------------
	if crate::Route::Branch::Predicate::Uses_Channel_Server::Fn(&Route) {
		#[cfg(feature = "RouteIPC")]
		{
			app.manage(crate::IPC::ChannelServer::Contract::NewState::Fn());

			dev_log!(
				"lifecycle",
				"[Boot] [R5] ChannelServer active \
				 (Transport={})",
				crate::Route::Dimension::Transport::As_Str::Fn(Route.Transport)
			);
		}

		#[cfg(not(feature = "RouteIPC"))]
		{
			dev_log!(
				"lifecycle",
				"error: [Boot] [R5] ChannelServer is not \
				 compiled (RouteIPC feature off); build \
				 with RouteIPC for Transport={}",
				crate::Route::Dimension::Transport::As_Str::Fn(Route.Transport)
			);
		}
	} else {
		dev_log!(
			"lifecycle",
			"[Boot] [Route] ChannelServer inactive \
			 (Transport={}, Workbench={})",
			crate::Route::Dimension::Transport::As_Str::Fn(Route.Transport),
			crate::Route::Dimension::Workbench::As_Str::Fn(Route.Workbench)
		);
	}

	dev_log!(
		"lifecycle",
		"[Lifecycle] [Setup] ServiceRegistry initialized and services registered."
	);

	// ---------------------------------------------------------
	// [DNS Server] Optional Hickory DNS server (feature + env gated)
	// ---------------------------------------------------------
	// The DNS server is test/opt-in only: it is compiled in only with the
	// `MistDNS` feature (off by default) and starts only when `MistDNS`
	// enables it at runtime (`Enabled`, `1`, `true` or `On`). When either
	// gate is off the managed `DNSPort` state is still registered as `0` so
	// the DNS diagnostic commands keep answering.
	#[cfg(feature = "MistDNS")]
	{
		// Resolved through the generated Environment snapshot: a runtime
		// override still wins for dev, then the value baked from the resolved
		// profile/overlay env (`.env.Land*` + build overrides), then the
		// default. A raw `env::var` here ignored the resolved env when the
		// packaged binary was launched without re-exporting the build vars.
		let MistDNSSetting = crate::LandFixTier::Baked
			.Resolve("MistDNS")
			.unwrap_or_else(|| String::from("Disabled"));

		if !Mist::Function::Enabled_Value::Fn(&MistDNSSetting) {
			app.manage(DNSPort::SchemeDNSPort(0));

			dev_log!(
				"lifecycle",
				"[Lifecycle] [Setup] MistDNS={} - DNS server disabled",
				MistDNSSetting
			);
		} else if !crate::Route::Branch::Predicate::Uses_Shims::Fn(&Route) {
			app.manage(DNSPort::SchemeDNSPort(0));

			dev_log!(
				"lifecycle",
				"[Boot] [Route] DNS/land:// shim SKIPPED for {} (Workbench={})",
				Route.Route,
				crate::Route::Dimension::Workbench::As_Str::Fn(Route.Workbench)
			);
		} else {
			// The library checks the runtime environment too; make the baked
			// setting visible to it when the shell did not export it.
			if Hosted::Environment::Read::OS("MistDNS").is_none() {
				unsafe {
					std::env::set_var("MistDNS", &MistDNSSetting);
				}
			}

			// The bind only has to complete before the first land://
			// request, and none can arrive until `WindowBuild` (inside
			// `AppLifecycleSetup` below) navigates the webview - after
			// the directory/config work in the lifecycle setup. Binding
			// on the blocking pool overlaps the port probe with the
			// rest of setup instead of serializing it here. The task
			// installs the `DNSPort` managed state the moment the bind
			// resolves; `Mist::Function::Port::Fn()` exposes the same value
			// process-wide for anything that races the task.
			dev_log!(
				"lifecycle",
				"[Lifecycle] [Setup] Starting DNS server in background (preferred port {})...",
				Common::Generated::Endpoint::MistDNS_DefaultPort
			);

			let DNSAppHandle = app.handle().clone();

			Hosted::Execution::Spawn::Tauri_Blocking(
				Hosted::Execution::Lane::ExecutionLane::Background,
				move || {
					let BoundPort = Mist::Function::Start::Fn(
						Common::Generated::Endpoint::MistDNS_DefaultPort,
					)
						.unwrap_or_else(|e| {
							dev_log!(
								"lifecycle",
								"warn: [Lifecycle] [Setup] Failed to start DNS server on port {}: {}",
								Common::Generated::Endpoint::MistDNS_DefaultPort,
								e
							);

							// Fallback to random port if preferred port fails
							Mist::Function::Start::Fn(0).unwrap_or_else(|e| {
								dev_log!(
									"lifecycle",
									"error: [Lifecycle] [Setup] Completely failed to start DNS server: {}",
									e
								);

								0 // Return 0 as error indicator
							})
						});

					if BoundPort == 0 {
						dev_log!(
							"lifecycle",
							"warn: [Lifecycle] [Setup] DNS server failed to start, land:// protocol will not be \
						 available"
						);
					} else {
						dev_log!(
							"lifecycle",
							"[Lifecycle] [Setup] DNS server started successfully on port {}",
							BoundPort
						);

						// Initialize DNS startup time for tracking
						crate::Binary::Build::Support::DNSCommands::DTO::StartupTime::Init::Fn();
					}

					// Register DNSPort as managed state for Tauri commands
					// (0 on failure).
					DNSAppHandle.manage(DNSPort::SchemeDNSPort(BoundPort));
				},
			);
		}
	}

	#[cfg(not(feature = "MistDNS"))]
	{
		app.manage(DNSPort::SchemeDNSPort(0));

		dev_log!(
			"lifecycle",
			"[Lifecycle] [Setup] MistDNS feature off - DNS server not compiled"
		);
	}

	// ---------------------------------------------------------
	// [Mist WebSocket] Optional Sky↔Mountain direct transport
	// ---------------------------------------------------------
	// `TierWebSocket=Mist` activates a localhost JSON-RPC
	// WebSocket on port 5051 (intentionally reusing the
	// `MountainDebugREPL` endpoint row's generated address) that Sky's
	// TauriMainProcessService
	// can use for high-frequency IPC (`storage:updateItem`,
	// decoration updates, model changes) instead of the
	// Tauri-invoke + Mountain-gRPC double hop. `Disabled` (the
	// default) skips the bind entirely so the surface stays
	// pure Tauri. The registry's fallback handler bridges every
	// inbound `{ method, params }` frame into the same dispatch
	// path the `MountainIPCInvoke` Tauri command uses, so the
	// full WindServiceHandlers surface is reachable over the
	// WebSocket without per-method registration.
	#[cfg(feature = "MistWebSocket")]
	{
		// The generated FeatureCore capability query resolves the runtime
		// `TierWebSocket` override first, then the selected profile's resolved
		// `WebSocket` capability, then the registry default.
		let TierWebSocketSetting =
			crate::Generated_FeatureCore::Runtime::Capability::Resolve(
				"WebSocket",
			)
			.unwrap_or_else(|| String::from("Disabled"));

		if TierWebSocketSetting == "Mist"
			&& crate::Route::Branch::Predicate::Uses_Shims::Fn(&Route)
		{
			dev_log!(
				"lifecycle",
				"[Lifecycle] [Setup] TierWebSocket=Mist - starting WebSocket transport on {}",
				Common::Generated::Endpoint::MountainDebugREPL_DefaultAddress
			);

			let MistRegistry =
				Mist::WebSocket::Registry::WebSocketRegistry::New();

			let MistSecret = Mist::WebSocket::Secret::WebSocketSecret::random();

			// Expose the secret to Cocoon/Sky via env. The
			// workbench config helper (`NativeHost::
			// GetWebSocketConfig`) reads MountainWebSocketSecret
			// + Port to surface them in the configuration payload
			// that Sky consumes.
			unsafe {
				std::env::set_var(
					"MountainWebSocketSecret",
					MistSecret.AsHex(),
				);

				std::env::set_var(
					"MountainWebSocketPort",
					Common::Generated::Endpoint::MountainDebugREPL_DefaultPort
						.to_string(),
				);
			}

			let MistAppHandle = app.handle().clone();

			Hosted::Execution::Spawn::Tauri(
				Hosted::Execution::Lane::ExecutionLane::Background,
				async move {
					MistRegistry
						.RegisterDefault(std::sync::Arc::new(
							move |Method: String, Params: serde_json::Value| {
								let HandleForCall = MistAppHandle.clone();

								Box::pin(async move {
									crate::IPC::WindServiceHandlers::Entry::MountainIPCInvoke::Fn(
								HandleForCall,

								Method,

								{ let Eliminated: Vec<serde_json::Value> = match Params {
								serde_json::Value::Array(Item) => Item,

								serde_json::Value::Null => vec![],

								Other => vec![Other],
								}; Eliminated },
							)
							.await
								})
									as futures_util::future::BoxFuture<
										'static,
										Result<serde_json::Value, String>,
									>
							},
						))
						.await;

					dev_log!(
						"lifecycle",
						"[Lifecycle] [Mist] IPC bridge registered - all MountainIPCInvoke methods reachable \
					 over WebSocket"
					);

					match Mist::WebSocket::Serve::Fn(
					Common::Generated::Endpoint::MountainDebugREPL_DefaultPort,

					Some(MistSecret),

					MistRegistry,
				)
				.await
				{
					Err(Error) => {
						dev_log!(
							"lifecycle",

							"warn: [Lifecycle] [Mist] WebSocket server exited: {:?}",

							Error
						);
					},

					Ok(_) => {},
				}
				},
			);
		} else {
			dev_log!(
				"lifecycle",
				"[Lifecycle] [Setup] TierWebSocket={} - WebSocket transport disabled",
				TierWebSocketSetting
			);
		}
	}

	#[cfg(not(feature = "MistWebSocket"))]
	{
		dev_log!(
			"lifecycle",
			"[Lifecycle] [Setup] MistWebSocket feature off - WebSocket transport not compiled"
		);
	}

	let AppHandle = app.handle().clone();

	TraceStep!("[Lifecycle] [Setup] AppHandle acquired.");

	// ---------------------------------------------------------
	// Setup application lifecycle through AppLifecycle module
	// ---------------------------------------------------------

	match AppLifecycleSetup(
		app,
		AppHandle.clone(),
		LocalhostURL.clone(),
		Route.clone(),
		scheduler.clone(),
		app_state.clone(),
	) {
		Err(e) => {
			dev_log!(
				"lifecycle",
				"error: [Lifecycle] [Setup] Failed to setup lifecycle: {}",
				e
			);
		},

		Ok(_) => {},
	}

	Ok(())
}

use std::sync::Arc;

use Echo::Scheduler::EchoScheduler as Scheduler;
use tauri::{App, Manager};

use crate::{
	ApplicationState::State::ApplicationState::SharedApplicationState::ApplicationStateSharedApplicationState as SharedApplicationState,
	Binary::{
		Build::Builder::{
			Scheme::{
				DNSPort,
				Registry::{InitServiceRegistry, RegisterLandService},
			},
			ServiceRegistry::ServiceRegistry::ServiceRegistryServiceRegistry as ServiceRegistryFn,
		},
		Main::AppLifecycle::Setup::Fn as AppLifecycleSetup,
	},
	dev_log,
};
