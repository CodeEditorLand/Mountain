//! # LibraryMountain::Binary::Main::Entry::Setup: Tauri setup hook body
//!
//! ## Contract
//!
//! - `Fn(App, LocalhostURL, ServerPort, Route, scheduler, app_state) ->
//!   Result<(), Box<dyn Error>>`: initializes the service registry and
//!   registers the `land://` services, manages the R5 `ChannelServer` state
//!   when routed, starts the DNS server (only with the `MistDNS` feature and
//!   `MistDNS=Enabled`) and the Mist WebSocket transport (only with the
//!   `MistWebSocket` feature and `TierWebSocket=Mist`), then calls
//!   `AppLifecycleSetup`.
//! - Refuses a setup failure by logging it and returning `Ok(())` (mechanism:
//!   `match` on `AppLifecycleSetup`).
//!
//! ## Limits
//!
//! - Does not build the Tauri app (`Window`) or run the event loop (`Run`).
//!
//! Because: the setup hook must register services and start background
//! transports before the first window navigation.

use std::sync::Arc;

use Echo::Scheduler::Struct as Scheduler;

use tauri::{App, Manager};

use crate::{
	ApplicationState::State::ApplicationState::SharedApplicationState,
	Binary::{
		Build::{
			Scheme::{DNSPort, InitServiceRegistry, RegisterLandService},
			ServiceRegistry::ServiceRegistry as ServiceRegistryFn,
		},
		Main::AppLifecycle::AppLifecycleSetup,
	},
	dev_log,
};

/// Runs the Tauri setup hook body for the built application.
pub fn Fn(
	app:&mut App,

	LocalhostURL:String,

	ServerPort:u16,

	Route:crate::Route::Struct,

	scheduler:Arc<Scheduler>,

	app_state:SharedApplicationState,
) -> Result<(), Box<dyn std::error::Error>> {

	dev_log!("lifecycle", "[Lifecycle] [Setup] Setup hook started.");

	dev_log!("lifecycle", "[Lifecycle] [Setup] LocalhostUrl={}", LocalhostURL);

	// ---------------------------------------------------------
	// [Service Registry] Initialize service registry for
	// land:// routing
	// ---------------------------------------------------------
	dev_log!(
		"lifecycle",

		"[Lifecycle] [Setup] Initializing ServiceRegistry for land:// scheme..."
	);

	let service_registry = ServiceRegistryFn::new();

	InitServiceRegistry(service_registry.clone());

	// ---------------------------------------------------------
	// [Service Registry] Register local HTTP services
	// ---------------------------------------------------------
	// Register the main code editor service
	dev_log!(
		"lifecycle",

		"[Lifecycle] [Setup] Registering code.editor.land service on port {}",

		ServerPort
	);

	RegisterLandService("code.editor.land", ServerPort);

	// Register API editor service (same port for now, can be
	// separate later)
	RegisterLandService("api.editor.land", ServerPort);

	// Register assets editor service (same port for now, can be
	// separate later)
	RegisterLandService("assets.editor.land", ServerPort);

	// Make the registry available as managed state for Tauri
	// commands
	app.manage(service_registry);

	// ---------------------------------------------------------
	// [IPC] [ChannelServer] R5 vanilla ChannelServer state
	// ---------------------------------------------------------
	if crate::Route::Uses_Channel_Server(&Route) {
		#[cfg(feature = "RouteIPC")]
		{
			app.manage(crate::IPC::ChannelServer::New_State());

			dev_log!(
				"lifecycle",

				"[Boot] [R5] ChannelServer active \
				 (Transport={})",
				crate::Route::Transport::As_Str(Route.Transport)
			);
		}

		#[cfg(not(feature = "RouteIPC"))]
		{
			dev_log!(
				"lifecycle",

				"error: [Boot] [R5] ChannelServer is not \
				 compiled (RouteIPC feature off); build \
				 with RouteIPC for Transport={}",
				crate::Route::Transport::As_Str(Route.Transport)
			);
		}
	} else {
		dev_log!(
			"lifecycle",

			"[Boot] [Route] ChannelServer inactive \
			 (Transport={}, Workbench={})",
			crate::Route::Transport::As_Str(Route.Transport),

			crate::Route::Workbench::As_Str(Route.Workbench)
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
		let MistDNSSetting = std::env::var("MistDNS")
			.unwrap_or_else(|_| env!("MistDNS", "Disabled").to_string());

		if !Mist::Enabled_Value(&MistDNSSetting) {
			app.manage(DNSPort(0));

			dev_log!(
				"lifecycle",

				"[Lifecycle] [Setup] MistDNS={} - DNS server disabled",

				MistDNSSetting
			);
		} else if !crate::Route::Uses_Shims(&Route) {
			app.manage(DNSPort(0));

			dev_log!(
				"lifecycle",

				"[Boot] [Route] DNS/land:// shim SKIPPED for {} (Workbench={})",

				Route.Route,

				crate::Route::Workbench::As_Str(Route.Workbench)
			);
		} else {
			// The library checks the runtime environment too; make the baked
			// setting visible to it when the shell did not export it.
			if std::env::var_os("MistDNS").is_none() {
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
			// resolves; `Mist::Port()` exposes the same value
			// process-wide for anything that races the task.
			dev_log!(
				"lifecycle",

				"[Lifecycle] [Setup] Starting DNS server in background (preferred port 5380)..."
			);

			let DNSAppHandle = app.handle().clone();

			tauri::async_runtime::spawn_blocking(move || {
				let BoundPort = Mist::start(5380).unwrap_or_else(|e| {
					dev_log!(
						"lifecycle",

						"warn: [Lifecycle] [Setup] Failed to start DNS server on port 5380: {}",

						e
					);

					// Fallback to random port if preferred port fails
					Mist::start(0).unwrap_or_else(|e| {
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
					crate::Binary::Build::DNSCommands::StartupTime::Init::Fn();
				}

				// Register DNSPort as managed state for Tauri commands
				// (0 on failure).
				DNSAppHandle.manage(DNSPort(BoundPort));
			});
		}
	}

	#[cfg(not(feature = "MistDNS"))]
	{
		app.manage(DNSPort(0));

		dev_log!(
			"lifecycle",

			"[Lifecycle] [Setup] MistDNS feature off - DNS server not compiled"
		);
	}

	// ---------------------------------------------------------
	// [Mist WebSocket] Optional Sky↔Mountain direct transport
	// ---------------------------------------------------------
	// `TierWebSocket=Mist` activates a localhost JSON-RPC
	// WebSocket on port 5051 that Sky's TauriMainProcessService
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
		let TierWebSocketSetting = std::env::var("TierWebSocket")
			.unwrap_or_else(|_| env!("TierWebSocket", "Disabled").to_string());

		if TierWebSocketSetting == "Mist" && crate::Route::Uses_Shims(&Route) {
			dev_log!(
				"lifecycle",

				"[Lifecycle] [Setup] TierWebSocket=Mist - starting WebSocket transport on 127.0.0.1:5051"
			);

			let MistRegistry = Mist::WebSocket::Registry::Struct::New();

			let MistSecret = Mist::WebSocket::Secret::Struct::random();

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

				std::env::set_var("MountainWebSocketPort", "5051");
			}

			let MistAppHandle = app.handle().clone();

			tokio::spawn(async move {
				MistRegistry
					.RegisterDefault(std::sync::Arc::new(
						move |Method:String, Params:serde_json::Value| {
							let HandleForCall = MistAppHandle.clone();

							Box::pin(async move {
								crate::IPC::WindServiceHandlers::mountain_ipc_invoke(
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
					5051,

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
			});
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
