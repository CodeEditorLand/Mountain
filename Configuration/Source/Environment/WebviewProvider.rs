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
//! - `RegisterWebviewViewProvider` and `UnregisterWebviewViewProvider` emit
//!   `sky://webview/registerView` / `sky://webview/unregisterView` with the
//!   view id, options, provider handle and sidecar; `RegisterWebviewPanelSerializer`
//!   emits `sky://webview/registerSerializer` with the view type, provider
//!   handle and sidecar. An emit failure propagates as `IPCError`.
//! - `MUST NOT` implement panel/HTML/messaging behaviour in this file; the
//!   registration events above are the only direct emits here. Child errors
//!   propagate as `Error_Common::Enum`.
//!
//! ## Limits
//!
//! - Nothing at this level beyond delegation and the three registration
//!   events: the children own validation, state, caching, theming and events.
//! - View-provider and serializer registration is event-only here: no
//!   Mountain-side registry is kept, so unregistering an unknown view id is a
//!   successful emit rather than an error.
//! - The private `WebviewMessageContext` declared here is not used by the trait
//!   impl; `Messaging.rs` declares its own.

use std::collections::HashMap;

use Common::{
	Error::Common as Error_Common,
	IPC::SkyEvent,
	Webview,
	Webview::Provider::Trait as _,
};
use async_trait::async_trait;
use serde_json::Value;
use tauri::Emitter;

use super::MountainEnvironment::MountainEnvironment;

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

mod Theme;

// TODO: custom protocols, screenshot/thumbnail generation, performance
// monitoring (CPU/memory), webview clustering, state snapshots for debugging,
// accessibility audit, pause-when-hidden, resource preloading, offline mode
// (service workers), session migration, debugging tools. Create, dispose,
// reveal, set-options, set-html and post-message emit OTLP spans.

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

	/// Registers a webview panel serializer by emitting
	/// `sky://webview/registerSerializer`.
	async fn RegisterWebviewPanelSerializer(
		&self,

		ViewType:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		self.ApplicationHandle
			.emit::<Value>(
				SkyEvent::Enum::WebviewRegisterSerializer.AsStr(),
				serde_json::json!({
					"providerHandle": ProviderHandle,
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

	/// Registers a webview view provider by emitting
	/// `sky://webview/registerView`.
	async fn RegisterWebviewViewProvider(
		&self,

		ViewID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,

		Options:Option<Value>,
	) -> Result<(), Error_Common::Enum> {
		self.ApplicationHandle
			.emit::<Value>(
				SkyEvent::Enum::WebviewRegisterView.AsStr(),
				serde_json::json!({
					"handle": ViewID.clone(),
					"options": Options,
					"providerHandle": ProviderHandle,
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

	/// Removes a webview view provider by emitting
	/// `sky://webview/unregisterView`.
	async fn UnregisterWebviewViewProvider(
		&self,

		ViewID:String,
	) -> Result<(), Error_Common::Enum> {
		self.ApplicationHandle
			.emit::<Value>(
				SkyEvent::Enum::WebviewUnregisterView.AsStr(),
				serde_json::json!({
					"handle": ViewID.clone(),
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
}
