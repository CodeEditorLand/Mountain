//! # LibraryMountain::Environment::WebviewProvider: webview provider trait implementation
//!
//! ## Contract
//!
//! - `Webview::Provider::Trait for MountainEnvironment`: delegates
//!   `CreateWebviewPanel`, `DisposeWebviewPanel`, `RevealWebviewPanel`,
//!   `SetWebviewOptions`, `SetWebviewHTML` and `PostMessageToWebview` to the
//!   private `Configuration`, `Lifecycle` and `Messaging` submodules.
//! - `MUST` cache the last HTML per `(extension, view type)` pair in the
//!   bounded process-wide `Cache` submodule so a newly created panel of the
//!   same kind can paint its last content immediately; `SetWebviewHTML`
//!   refreshes the cache and `CreateWebviewPanel` re-serves it.
//! - `MUST` classify the active color theme through the `Theme` submodule and
//!   include the theme kind in the initial webview state; a theme lookup
//!   failure falls back to dark.
//! - `RegisterWebviewViewProvider` and `RegisterWebviewPanelSerializer` store
//!   the provider handle and sidecar in
//!   `ApplicationState.Feature.Webviews.{ViewProviders,Serializers}` (view
//!   providers and serializers also store their options) and emit
//!   `sky://webview/registerView` /
//!   `sky://webview/registerSerializer` with the view id or view type,
//!   provider handle and sidecar (plus `options` for both); a zero
//!   `ProviderHandle` is replaced by a freshly minted handle. An empty view id
//!   or view type is refused with `InvalidArgument` and an emit failure
//!   propagates as `IPCError`.
//! - `UnregisterWebviewViewProvider` removes the view provider from
//!   `Feature.Webviews.ViewProviders` and emits
//!   `sky://webview/unregisterView` with the view id and the removed provider
//!   handle as `handle`/`providerHandle` (`null` when no registration was
//!   recorded); an unknown view id is still emitted so the shell can drop a
//!   stale resolver.
//! - Registration events also carry `known` (whether a previous registration
//!   was replaced) and `previousHandle`; an unregister of an unknown id emits
//!   `known: false` instead of failing. `UnregisterWebviewPanelSerializer`
//!   applies the same semantics and emits `sky://webview/unregisterSerializer`.
//! - `SetWebviewPaused`/`SetWebviewOffline` update the panel's runtime state
//!   and evaluate the `land:webview-pause`/`land:webview-resume`/
//!   `land:webview-offline` content-script events; `SetWebviewCluster` assigns
//!   an explicit cluster; `GetWebviewRuntime`/`GetWebviewClusters` report the
//!   runtime state and grouping.
//! - `RegisterWebviewCustomProtocol`/`UnregisterWebviewCustomProtocol` update
//!   the panel's navigation allow-list; `Lifecycle` installs an
//!   `on_navigation` policy that allows loopback `http`/`https`, the Tauri
//!   schemes and registered custom schemes only.
//! - `MigrateWebviewSession` moves a panel's last HTML and runtime state from
//!   an old handle to an existing new handle.
//! - `MUST NOT` implement panel/HTML/messaging behaviour in this file; the
//!   registration events above are the only direct emits here. Child errors
//!   propagate as `Error_Common::Enum`.
//!
//! ## Limits
//!
//! - Panel validation, state, caching, theming and events live in the
//!   children; this file owns registration state/events and the runtime
//!   feature surface.
//! - View-provider and serializer registrations are process-local and are not
//!   persisted; a restart loses them until the extension host re-registers.
//!   Unregistering an unknown view id is an idempotent emit, not an error.
//! - Custom protocol registration is navigation-policy state only: Tauri
//!   registers URI-scheme handlers on the app `Builder` before windows exist,
//!   so a panel cannot install a runtime protocol handler here.
//! - Screenshot/thumbnail capture and its options are explicitly not
//!   implemented: Tauri 2.13's `WebviewWindow` exposes no screenshot API, so
//!   no screenshot option is accepted and `GetWebviewRuntime` reports
//!   activity/visibility counters instead of CPU, memory or pixels.
//! - Offline mode is a provider state plus content-script event; it does not
//!   intercept network requests.
//! - Session migration copies state between handles that already exist; it
//!   does not recreate a disposed panel or serialize state across restarts.
//! - Serializer options are stored as the opaque ext-host `options` value
//!   (`WebviewProviderRegistration.Options`) and emitted on
//!   `sky://webview/registerSerializer` as `options`; they are not validated,
//!   interpreted or persisted across restarts (the registration record is
//!   process-local). The ext-host `$registerSerializer(viewType, options)`
//!   request forwards `options` through the Common trait's `Options`
//!   parameter.
//! - The private `WebviewMessageContext` declared here is not used by the trait
//!   impl; `Messaging.rs` declares its own.
//! - `PostMessageToWebview` normalizes a `{ message, buffers | transfer |
//!   arrayBuffers }` wrapper (and base64-encodes a raw byte array) before
//!   emitting the `WebviewMessage` envelope plus canonical `{ handle, message,
//!   buffers }` keys; binary buffers still travel as base64 strings or byte
//!   arrays over the JSON boundary. The reverse direction
//!   (`SetupWebviewMessageListenerImpl`) forwards the webview's base64
//!   `buffers`/`transfer`/`arrayBuffers` list to Cocoon alongside the message.

use std::collections::HashMap;

use Common::{
	Error::Common as Error_Common,
	IPC::SkyEvent,
	Webview,
	Webview::Provider::Trait as _,
};
use async_trait::async_trait;
use serde_json::Value;
use tauri::{Emitter, Manager};

use super::MountainEnvironment::MountainEnvironment;
use crate::ApplicationState::State::FeatureState::Webviews::WebviewProviderRegistration;

// Atomic public DTOs (one export per file).
/// Webview lifecycle state enum - `Unloaded`, `Loading`, `Loaded`, `Visible`,
/// `Hidden`, `Disposed`.
pub mod WebviewLifecycleState;

/// Webview message DTO - carries the message identifier, type tag, payload
/// and optional source for `postMessage` IPC.
pub mod WebviewMessage;

// Private submodules - implementation only, accessed through the
// trait impl below.
mod Configuration;

mod Cache;

mod Lifecycle;

mod Messaging;

mod Runtime;

mod Theme;

/// Webview message handler context; unused here (`Messaging.rs` declares its
/// own).
struct WebviewMessageContext {
	/// Webview window handle.
	Handle:String,

	/// Sidecar that owns the extension host.
	SideCarIdentifier:Option<String>,

	/// Pending response senders keyed by message identifier.
	PendingResponses:HashMap<String, tokio::sync::oneshot::Sender<Value>>,
}

#[async_trait]
impl Webview::Provider::Trait for MountainEnvironment {
	/// Creates a new Webview panel with proper security isolation.
	async fn CreateWebviewPanel(
		&self,

		extension_data_value:Value,

		view_type:String,

		title:String,

		_show_options_value:Value,

		panel_options_value:Value,

		content_options_value:Value,
	) -> Result<String, Error_Common::Enum> {
		Lifecycle::CreateWebviewPanelImpl(
			self,
			extension_data_value,
			view_type,
			title,
			_show_options_value,
			panel_options_value,
			content_options_value,
		)
		.await
	}

	/// Disposes a Webview panel and cleans up all associated resources.
	async fn DisposeWebviewPanel(
		&self,

		handle:String,
	) -> Result<(), Error_Common::Enum> {
		Lifecycle::DisposeWebviewPanelImpl(self, handle).await
	}

	/// Reveals (shows and focuses) a Webview panel.
	async fn RevealWebviewPanel(
		&self,

		handle:String,

		_show_options_value:Value,
	) -> Result<(), Error_Common::Enum> {
		Lifecycle::RevealWebviewPanelImpl(self, handle, _show_options_value)
			.await
	}

	/// Sets Webview options (title, icon, etc.).
	async fn SetWebviewOptions(
		&self,

		handle:String,

		options_value:Value,
	) -> Result<(), Error_Common::Enum> {
		Configuration::SetWebviewOptionsImpl(self, handle, options_value).await
	}

	/// Sets the HTML content of a Webview.
	async fn SetWebviewHTML(
		&self,

		handle:String,

		html:String,
	) -> Result<(), Error_Common::Enum> {
		Configuration::SetWebviewHTMLImpl(self, handle, html).await
	}

	/// Posts a message to a Webview with proper error handling.
	async fn PostMessageToWebview(
		&self,

		handle:String,

		message:Value,
	) -> Result<bool, Error_Common::Enum> {
		Messaging::PostMessageToWebviewImpl(self, handle, message).await
	}

	/// Records a webview panel serializer in
	/// `Feature.Webviews.Serializers` and emits
	/// `sky://webview/registerSerializer`.
	async fn RegisterWebviewPanelSerializer(
		&self,

		ViewType:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,

		Options:Option<Value>,
	) -> Result<(), Error_Common::Enum> {
		if ViewType.is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"ViewType".into(),
				Reason:"A webview panel serializer requires a non-empty view \
				        type"
					.into(),
			});
		}

		let EffectiveHandle = match ProviderHandle {
			0 => self.ApplicationState.GetNextProviderHandle(),

			Handle => Handle,
		};

		let PreviousHandle = self
			.ApplicationState
			.Feature
			.Webviews
			.GetSerializer(&ViewType)
			.map(|Registration| Registration.Handle);

		self.ApplicationState
			.Feature
			.Webviews
			.RegisterSerializer(
				ViewType.clone(),
				WebviewProviderRegistration {
					Handle:EffectiveHandle,
					Options:Options.clone(),
					Sidecar:SideCarIdentifier.clone(),
				},
			);

		self.ApplicationHandle
			.emit::<Value>(
				SkyEvent::Enum::WebviewRegisterSerializer.AsStr(),
				serde_json::json!({
					"known": PreviousHandle.is_some(),
					"options": Options,
					"previousHandle": PreviousHandle,
					"providerHandle": EffectiveHandle,
					"sidecar": SideCarIdentifier,
					"viewType": ViewType,
				}),
			)
			.map_err(|Error| Error_Common::Enum::IPCError {
				Description:format!(
					"Failed to emit webview serializer registration: {}",
					Error
				),
			})
	}

	/// Records a webview view provider in `Feature.Webviews.ViewProviders`
	/// and emits `sky://webview/registerView`.
	async fn RegisterWebviewViewProvider(
		&self,

		ViewID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,

		Options:Option<Value>,
	) -> Result<(), Error_Common::Enum> {
		if ViewID.is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"ViewID".into(),
				Reason:"A webview view provider requires a non-empty view id"
					.into(),
			});
		}

		let EffectiveHandle = match ProviderHandle {
			0 => self.ApplicationState.GetNextProviderHandle(),

			Handle => Handle,
		};

		let PreviousHandle = self
			.ApplicationState
			.Feature
			.Webviews
			.GetViewProvider(&ViewID)
			.map(|Registration| Registration.Handle);

		self.ApplicationState
			.Feature
			.Webviews
			.RegisterViewProvider(
				ViewID.clone(),
				WebviewProviderRegistration {
					Handle:EffectiveHandle,
					Options:Options.clone(),
					Sidecar:SideCarIdentifier.clone(),
				},
			);

		self.ApplicationHandle
			.emit::<Value>(
				SkyEvent::Enum::WebviewRegisterView.AsStr(),
				serde_json::json!({
					"handle": EffectiveHandle,
					"known": PreviousHandle.is_some(),
					"options": Options,
					"previousHandle": PreviousHandle,
					"providerHandle": EffectiveHandle,
					"sidecar": SideCarIdentifier,
					"viewId": ViewID.clone(),
					"viewType": ViewID,
				}),
			)
			.map_err(|Error| Error_Common::Enum::IPCError {
				Description:format!(
					"Failed to emit webview view registration: {}",
					Error
				),
			})
	}

	/// Removes a webview view provider from `Feature.Webviews.ViewProviders`
	/// and emits `sky://webview/unregisterView`.
	async fn UnregisterWebviewViewProvider(
		&self,

		ViewID:String,
	) -> Result<(), Error_Common::Enum> {
		if ViewID.is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"ViewID".into(),
				Reason:"A webview view unregistration requires a non-empty \
				        view id"
					.into(),
			});
		}

		let Removed = self
			.ApplicationState
			.Feature
			.Webviews
			.UnregisterViewProvider(&ViewID);

		let Known = Removed.is_some();

		let ProviderHandle = Removed.map(|Registration| Registration.Handle);

		self.ApplicationHandle
			.emit::<Value>(
				SkyEvent::Enum::WebviewUnregisterView.AsStr(),
				serde_json::json!({
					"handle": ProviderHandle,
					"known": Known,
					"providerHandle": ProviderHandle,
					"viewId": ViewID,
				}),
			)
			.map_err(|Error| Error_Common::Enum::IPCError {
				Description:format!(
					"Failed to emit webview view unregistration: {}",
					Error
				),
			})
	}

	/// Removes a webview panel serializer and emits
	/// `sky://webview/unregisterSerializer`. An unknown view type is still
	/// emitted with `known: false` and a `null` provider handle.
	async fn UnregisterWebviewPanelSerializer(
		&self,

		ViewType:String,
	) -> Result<(), Error_Common::Enum> {
		if ViewType.is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"ViewType".into(),
				Reason:"A webview panel serializer requires a non-empty view \
				        type"
					.into(),
			});
		}

		let Removed = self
			.ApplicationState
			.Feature
			.Webviews
			.UnregisterSerializer(&ViewType);

		let Known = Removed.is_some();

		let ProviderHandle = Removed.map(|Registration| Registration.Handle);

		self.ApplicationHandle
			.emit::<Value>(
				SkyEvent::Enum::WebviewUnregisterSerializer.AsStr(),
				serde_json::json!({
					"known": Known,
					"providerHandle": ProviderHandle,
					"viewType": ViewType,
				}),
			)
			.map_err(|Error| Error_Common::Enum::IPCError {
				Description:format!(
					"Failed to emit webview serializer unregistration: {}",
					Error
				),
			})
	}

	/// Pauses or resumes a panel's content script.
	async fn SetWebviewPaused(
		&self,

		Handle:String,

		Paused:bool,
	) -> Result<(), Error_Common::Enum> {
		if !self
			.ApplicationState
			.Feature
			.Webviews
			.Contains(&Handle)
		{
			return Err(Error_Common::Enum::WebviewNotFound { Handle });
		}

		let Now = Runtime::NowMilliseconds();

		let _ = self
			.ApplicationState
			.Feature
			.Webviews
			.UpdateRuntime(&Handle, |State| {
				State.Paused = Paused;

				State.Performance.LastActivityAtMs = Now;

				if Paused {
					State.Performance.PauseStartedAtMs = Now;
				} else if State.Performance.PauseStartedAtMs > 0 {
					State.Performance.PausedDurationMs = State
						.Performance
						.PausedDurationMs
						.saturating_add(
							Now.saturating_sub(
								State.Performance.PauseStartedAtMs,
							),
						);

					State.Performance.PauseStartedAtMs = 0;
				}
			});

		if let Some(Window) = self.ApplicationHandle.get_webview_window(&Handle) {
			let Script = if Paused {
				Runtime::PauseScript()
			} else {
				Runtime::ResumeScript()
			};

			Window.eval(Script).map_err(|Error| {
				Error_Common::Enum::UserInterfaceInteraction {
					Reason:format!(
						"Failed to evaluate pause/resume script: {}",
						Error
					),
				}
			})?;
		}

		Ok(())
	}

	/// Marks a panel offline or online and notifies its content script.
	async fn SetWebviewOffline(
		&self,

		Handle:String,

		Offline:bool,
	) -> Result<(), Error_Common::Enum> {
		if !self
			.ApplicationState
			.Feature
			.Webviews
			.Contains(&Handle)
		{
			return Err(Error_Common::Enum::WebviewNotFound { Handle });
		}

		let Now = Runtime::NowMilliseconds();

		let _ = self
			.ApplicationState
			.Feature
			.Webviews
			.UpdateRuntime(&Handle, |State| {
				State.Offline = Offline;

				State.Performance.LastActivityAtMs = Now;
			});

		if let Some(Window) = self.ApplicationHandle.get_webview_window(&Handle) {
			Window
				.eval(Runtime::OfflineScript(Offline))
				.map_err(|Error| {
					Error_Common::Enum::UserInterfaceInteraction {
						Reason:format!(
							"Failed to evaluate offline script: {}",
							Error
						),
					}
				})?;
		}

		Ok(())
	}

	/// Assigns a panel to an explicit cluster, or clears the assignment.
	async fn SetWebviewCluster(
		&self,

		Handle:String,

		Cluster:Option<String>,
	) -> Result<(), Error_Common::Enum> {
		if !self
			.ApplicationState
			.Feature
			.Webviews
			.Contains(&Handle)
		{
			return Err(Error_Common::Enum::WebviewNotFound { Handle });
		}

		if let Some(Name) = &Cluster {
			if Name.is_empty() || Name.len() > 128 {
				return Err(Error_Common::Enum::InvalidArgument {
					ArgumentName:"Cluster".into(),
					Reason:"Cluster name must be between 1 and 128 bytes"
						.into(),
				});
			}
		}

		let _ = self
			.ApplicationState
			.Feature
			.Webviews
			.UpdateRuntime(&Handle, |State| {
				State.Cluster = Cluster;
			});

		Ok(())
	}

	/// Registers a custom scheme in one panel's navigation allow-list.
	async fn RegisterWebviewCustomProtocol(
		&self,

		Handle:String,

		Scheme:String,

		Options:Value,
	) -> Result<(), Error_Common::Enum> {
		if !self
			.ApplicationState
			.Feature
			.Webviews
			.Contains(&Handle)
		{
			return Err(Error_Common::Enum::WebviewNotFound { Handle });
		}

		if !Runtime::IsValidProtocolScheme(&Scheme) {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"Scheme".into(),
				Reason:format!(
					"'{Scheme}' is not a valid custom protocol scheme \
					 (lowercase [a-z][a-z0-9+.-]*, at most 32 bytes, not a \
					 reserved scheme)"
				),
			});
		}

		let _ = Options;

		let _ = self
			.ApplicationState
			.Feature
			.Webviews
			.UpdateRuntime(&Handle, |State| {
				if !State.CustomProtocols.iter().any(|Each| Each == &Scheme) {
					State.CustomProtocols.push(Scheme);
				}
			});

		Ok(())
	}

	/// Removes a custom scheme from one panel's navigation allow-list.
	async fn UnregisterWebviewCustomProtocol(
		&self,

		Handle:String,

		Scheme:String,
	) -> Result<(), Error_Common::Enum> {
		if !self
			.ApplicationState
			.Feature
			.Webviews
			.Contains(&Handle)
		{
			return Err(Error_Common::Enum::WebviewNotFound { Handle });
		}

		let _ = self
			.ApplicationState
			.Feature
			.Webviews
			.UpdateRuntime(&Handle, |State| {
				State.CustomProtocols.retain(|Each| Each != &Scheme);
			});

		Ok(())
	}

	/// Returns the runtime snapshot for one panel.
	async fn GetWebviewRuntime(
		&self,

		Handle:String,
	) -> Result<Value, Error_Common::Enum> {
		match self
			.ApplicationState
			.Feature
			.Webviews
			.GetRuntime(&Handle)
		{
			Some(State) => Ok(Runtime::RuntimeSnapshot(&State)),

			None => Err(Error_Common::Enum::WebviewNotFound { Handle }),
		}
	}

	/// Returns active panels grouped by cluster.
	async fn GetWebviewClusters(&self) -> Result<Value, Error_Common::Enum> {
		let Clusters = self.ApplicationState.Feature.Webviews.GetClusters();

		let mut Object = serde_json::Map::new();

		for (Cluster, Handles) in Clusters {
			Object.insert(Cluster, Value::Array(
				Handles.into_iter().map(Value::String).collect(),
			));
		}

		Ok(Value::Object(Object))
	}

	/// Moves a panel's last HTML and runtime state from one handle to another.
	async fn MigrateWebviewSession(
		&self,

		FromHandle:String,

		ToHandle:String,
	) -> Result<(), Error_Common::Enum> {
		if !self
			.ApplicationState
			.Feature
			.Webviews
			.Contains(&FromHandle)
		{
			return Err(Error_Common::Enum::WebviewNotFound {
				Handle:FromHandle,
			});
		}

		if !self
			.ApplicationState
			.Feature
			.Webviews
			.Contains(&ToHandle)
		{
			return Err(Error_Common::Enum::WebviewNotFound { Handle:ToHandle });
		}

		if let Some(HTML) = self
			.ApplicationState
			.Feature
			.Webviews
			.GetHTML(&FromHandle)
		{
			let _ = self
				.ApplicationState
				.Feature
				.Webviews
				.SetHTML(&ToHandle, HTML);
		}

		if self
			.ApplicationState
			.Feature
			.Webviews
			.MigrateRuntime(&FromHandle, &ToHandle)
		{
			if let Some(Window) =
				self.ApplicationHandle.get_webview_window(&ToHandle)
			{
				let _ = Window.eval(Runtime::ResumeScript());
			}
		}

		Ok(())
	}
}
