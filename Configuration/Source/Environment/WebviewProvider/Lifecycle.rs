//! # LibraryMountain::Environment::WebviewProvider::Lifecycle: webview panel lifecycle
//!
//! ## Contract
//!
//! - `CreateWebviewPanelImpl(<Environment>, <ExtensionData>, <ViewType>,
//!   <Title>, <ShowOptions>, <PanelOptions>, <ContentOptions>) ->
//!   Result<String, Error_Common::Enum>`: mints a UUID handle, validates
//!   content options, stores a `WebviewStateDTO` (`SideCarIdentifier =
//!   "cocoon-main"`), builds a Tauri window at the localhost `WebviewHost` URL
//!   with an initial-state script (including the classified theme kind and
//!   any cached HTML) and a navigation policy (loopback `http`/`https`, Tauri
//!   schemes and registered custom schemes only), installs the message
//!   listener, creates the panel runtime entry, starts the 500 ms visibility
//!   monitor (pauses/resumes the content script), re-serves cached HTML
//!   through `WebviewSetHTML`, emits `WebviewCreated` and returns the handle.
//! - `DisposeWebviewPanelImpl(<Environment>, <Handle>) -> Result<(),
//!   Error_Common::Enum>`: removes the message listener, aborts the visibility
//!   monitor, removes the runtime entry, closes the window (warning on
//!   failure), removes `ActiveWebviews` state and emits `WebviewDisposed`.
//! - `RevealWebviewPanelImpl(<Environment>, <Handle>, <ShowOptions>) ->
//!   Result<(), Error_Common::Enum>`: shows and focuses the window, sets
//!   `IsVisible`, emits `WebviewRevealed` and re-emits stored HTML when
//!   non-empty.
//! - Refuses unparseable content options with
//!   `Error_Common::Enum::InvalidArgument` (mechanism: `serde_json::from_value`
//!   `Result`), window create/show/focus failure with
//!   `UserInterfaceInteraction`, and an emit failure with `IPCError`
//!   (mechanism: `map_err`); a missing window on dispose or reveal is skipped
//!   (mechanism: `match`).
//!
//! ## Limits
//!
//! - Accepts and ignores `ShowOptions` in create and reveal.
//! - Cached HTML is keyed by `(extension, view type)` and comes from the
//!   process-wide `Cache`; the initial state snapshot may be read before the
//!   page's own listener is ready, so the HTML is also emitted after the
//!   message listener is installed.
//! - Falls back to `http://localhost:15536/Mountain/WebviewHost`, then to
//!   `WebviewUrl::App("WebviewHost.html")` if the URL does not parse.
//! - Dispose does not fail when closing the window fails; it only logs.
//! - The localhost port fallback is hard-coded.
//! - The navigation policy denies non-loopback `http`/`https` top-level
//!   navigation; a custom protocol scheme must be registered on the panel
//!   first, and Tauri still needs an app-level URI-scheme handler to serve it.
//! - The visibility monitor is a poll, not a native event; a hidden/shown
//!   transition shorter than 500 ms can be missed.

use Common::{Error::Common as Error_Common, IPC::SkyEvent, Webview};
use serde_json::{Value, json};
use tauri::{Emitter, Manager, WebviewWindowBuilder};
use uuid::Uuid;

use super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::{ApplicationState::DTO::WebviewStateDTO::WebviewStateDTO, dev_log};

/// Lifecycle operations implementation for MountainEnvironment. Emits the
/// `webview.create` OTLP span around the inner body.
pub(super) async fn CreateWebviewPanelImpl(
	env:&MountainEnvironment,

	extension_data_value:Value,

	view_type:String,

	title:String,

	show_options_value:Value,

	panel_options_value:Value,

	content_options_value:Value,
) -> Result<String, Error_Common::Enum> {
	let Start = crate::IPC::DevLog::NowNano::Fn();

	let Outcome = CreateWebviewPanelInner(
		env,
		extension_data_value,
		view_type.clone(),
		title,
		show_options_value,
		panel_options_value,
		content_options_value,
	)
	.await;

	let Kind = match &Outcome {
		Ok(_) => "ok",

		Err(_) => "error",
	};

	crate::otel_span!(
		"webview.create",
		Start,
		&[("viewType", view_type.as_str()), ("outcome", Kind)]
	);

	Outcome
}

/// Creates the webview window, stores its state, installs the listener and
/// emits `WebviewCreated`.
async fn CreateWebviewPanelInner(
	env:&MountainEnvironment,

	extension_data_value:Value,

	view_type:String,

	title:String,

	_show_options_value:Value,

	panel_options_value:Value,

	content_options_value:Value,
) -> Result<String, Error_Common::Enum> {
	let handle = Uuid::new_v4().to_string();

	let ExtensionIdentifier = M!(extension_data_value
		|> Key("id")
		|> Texted
		|> Map(str::to_string)
		|> Default);

	let CachedHTML = super::Cache::Get(&ExtensionIdentifier, &view_type);

	let ThemeKind = super::Theme::Kind(env).await;

	dev_log!(
		"extensions",
		"[WebviewProvider] Creating WebviewPanel with handle: {}, viewType: {}",
		handle,
		view_type
	);

	// Parse content options to ensure security settings

	let state = WebviewStateDTO {
		ContentOptions:{
			let Eliminated:Webview::DTO::Struct = serde_json::from_value(
				content_options_value.clone(),
			)
			.map_err(|error| {
				Error_Common::Enum::InvalidArgument {
					ArgumentName:"ContentOptions".into(),
					Reason:error.to_string(),
				}
			})?;

			Eliminated
		},

		ExtensionIdentifier:ExtensionIdentifier.clone(),

		Handle:handle.clone(),

		HTML:String::new(),

		IsActive:true,

		IsVisible:true,

		PanelOptions:panel_options_value.clone(),

		Ready:false,

		SideCarIdentifier:"cocoon-main".to_string(),

		Title:title.clone(),

		ViewType:view_type.clone(),
	};

	// Store the initial webview state.
	{
		let _ = env
			.ApplicationState
			.Feature
			.Webviews
			.ActiveWebviews
			.insert(handle.clone(), state);
	}

	// Create a new Tauri window for this webview with security settings.
	// Use the localhost plugin URL (http://localhost:PORT/Mountain/WebviewHost.html)
	// so the webview's scripts are served by the same localhost plugin as the
	// main window. WebviewUrl::App("WebviewHost.html") routes through
	// tauri::manager which has no assets when frontendDist is null.
	let title_clone = title.clone();

	let WebviewsForNavigation = env.ApplicationState.Feature.Webviews.clone();

	let HandleForNavigation = handle.clone();

	let WebviewHostURL =
		crate::IPC::WindServiceHandlers::Utilities::LocalhostURL::Get::Fn()
			.map(|Base| format!("{}/Mountain/WebviewHost", Base))
			.unwrap_or_else(|| {
				"http://localhost:15536/Mountain/WebviewHost".to_string()
			});

	let WebviewWindow = WebviewWindowBuilder::new(
		&env.ApplicationHandle,
		&handle,
		WebviewHostURL
			.parse::<url::Url>()
			.map(tauri::WebviewUrl::External)
			.unwrap_or_else(|_| {
				tauri::WebviewUrl::App("WebviewHost.html".into())
			}),
	)
	.title(title)
	.on_navigation(move |Url| {
		super::Runtime::IsNavigationAllowed(
			&WebviewsForNavigation,
			&HandleForNavigation,
			Url,
		)
	})
	.initialization_script(
		&Script!("Environment/WebviewProvider/InitialState").replace(
			"__LAND_INITIAL_STATE__",
			&json!({
				"CachedHTML": CachedHTML.clone().unwrap_or_default(),
				"Handle": handle,
				"Theme": ThemeKind,
				"Title": title_clone,
				"ViewType": view_type
			})
			.to_string(),
		),
	)
	.build()
	.map_err(|error| {
		dev_log!(
			"extensions",
			"error: [WebviewProvider] Failed to create Webview window: {}",
			error
		);

		Error_Common::Enum::UserInterfaceInteraction {
			Reason:error.to_string(),
		}
	})?;

	// Runtime state and the visibility monitor that pauses the content script
	// when the panel is hidden.
	super::Runtime::EnsureRuntime(env, &handle);

	super::Runtime::StartVisibilityMonitor(
		env,
		handle.clone(),
		WebviewWindow.clone(),
	);

	// Setup message listener for this Webview
	crate::Environment::WebviewProvider::Messaging::SetupWebviewMessageListenerImpl(env, handle.clone()).await?;

	// Re-serve the last content for this (extension, view type) pair so a
	// reopened panel paints immediately while the extension re-renders.
	if let Some(CachedHTML) = CachedHTML {
		if !CachedHTML.is_empty() {
			let _ = env
				.ApplicationState
				.Feature
				.Webviews
				.SetHTML(&handle, CachedHTML.clone());

			let _ = WebviewWindow.emit::<Value>(
				SkyEvent::Enum::WebviewSetHTML.AsStr(),
				json!({ "handle": handle, "html": CachedHTML }),
			);
		}
	}

	// Notify frontend about Webview creation
	env.ApplicationHandle
		.emit::<Value>(
			SkyEvent::Enum::WebviewCreated.AsStr(),

			json!({ "Handle": handle.clone(), "Title": title_clone, "ViewType": view_type.clone() }),
		)
		.map_err(|error| {
			Error_Common::Enum::IPCError { Description:format!("Failed to emit Webview creation event: {}", error) }
		})?;

	Ok(handle)
}

/// Disposes a Webview panel and cleans up all associated resources. Emits the
/// `webview.dispose` OTLP span.
pub(super) async fn DisposeWebviewPanelImpl(
	env:&MountainEnvironment,

	handle:String,
) -> Result<(), Error_Common::Enum> {
	let Start = crate::IPC::DevLog::NowNano::Fn();

	let Outcome = DisposeWebviewPanelInner(env, handle.clone()).await;

	let Kind = match &Outcome {
		Ok(_) => "ok",

		Err(_) => "error",
	};

	crate::otel_span!(
		"webview.dispose",
		Start,
		&[("handle", handle.as_str()), ("outcome", Kind)]
	);

	Outcome
}

/// Closes the window, drops state and emits `WebviewDisposed`.
async fn DisposeWebviewPanelInner(
	env:&MountainEnvironment,

	handle:String,
) -> Result<(), Error_Common::Enum> {
	dev_log!(
		"extensions",
		"[WebviewProvider] Disposing WebviewPanel: {}",
		handle
	);

	// Remove message listener
	let _ = crate::Environment::WebviewProvider::Messaging::RemoveWebviewMessageListenerImpl(env, &handle).await;

	// Stop the visibility monitor and drop the panel runtime state.
	super::Runtime::AbortVisibilityMonitor(env, &handle);

	let _ = env.ApplicationState.Feature.Webviews.RemoveRuntime(&handle);

	// Close the window
	match env.ApplicationHandle.get_webview_window(&handle) {
		Some(webview_window) => {
			match webview_window.close() {
				Err(error) => {
					dev_log!(
						"extensions",
						"warn: [WebviewProvider] Failed to close Webview \
						 window: {}",
						error
					);
				},

				Ok(_) => {},
			}
		},

		None => {},
	}

	// Remove state
	env.ApplicationState.Feature.Webviews.ActiveWebviews.remove(&handle);

	// Notify frontend about Webview disposal
	env.ApplicationHandle
		.emit::<Value>(
			SkyEvent::Enum::WebviewDisposed.AsStr(),
			json!({ "Handle": handle }),
		)
		.map_err(|error| {
			Error_Common::Enum::IPCError {
				Description:format!(
					"Failed to emit Webview disposal event: {}",
					error
				),
			}
		})?;

	Ok(())
}

/// Reveals (shows and focuses) a Webview panel. Emits the `webview.reveal`
/// OTLP span.
pub(super) async fn RevealWebviewPanelImpl(
	env:&MountainEnvironment,

	handle:String,

	show_options_value:Value,
) -> Result<(), Error_Common::Enum> {
	let Start = crate::IPC::DevLog::NowNano::Fn();

	let Outcome =
		RevealWebviewPanelInner(env, handle.clone(), show_options_value).await;

	let Kind = match &Outcome {
		Ok(_) => "ok",

		Err(_) => "error",
	};

	crate::otel_span!(
		"webview.reveal",
		Start,
		&[("handle", handle.as_str()), ("outcome", Kind)]
	);

	Outcome
}

/// Shows and focuses the window, marks it visible and re-serves stored HTML.
async fn RevealWebviewPanelInner(
	env:&MountainEnvironment,

	handle:String,

	_show_options_value:Value,
) -> Result<(), Error_Common::Enum> {
	dev_log!(
		"extensions",
		"[WebviewProvider] Revealing WebviewPanel: {}",
		handle
	);

	match env.ApplicationHandle.get_webview_window(&handle) {
		Some(webview_window) => {
			webview_window.show().map_err(|error| {
				Error_Common::Enum::UserInterfaceInteraction {
					Reason:format!("Failed to show Webview window: {}", error),
				}
			})?;

			webview_window.set_focus().map_err(|error| {
				Error_Common::Enum::UserInterfaceInteraction {
					Reason:format!("Failed to focus Webview window: {}", error),
				}
			})?;

			// Update visibility state
			env.ApplicationState.Feature.Webviews.ActiveWebviews.update(
				&handle,
				|_, state| {
					state.IsVisible = true;
				},
			);

			// Emit visibility event
			env.ApplicationHandle
				.emit::<Value>(
					SkyEvent::Enum::WebviewRevealed.AsStr(),
					json!({ "Handle": handle }),
				)
				.map_err(|error| {
					Error_Common::Enum::IPCError {
						Description:format!(
							"Failed to emit Webview revealed event: {}",
							error
						),
					}
				})?;

			// Re-serve the stored HTML so a restored panel paints its last
			// content without waiting for the extension to set it again.
			match env.ApplicationState.Feature.Webviews.GetHTML(&handle) {
				Some(StoredHTML) if !StoredHTML.is_empty() => {
					let _ = env.ApplicationHandle.emit::<Value>(
						SkyEvent::Enum::WebviewSetHTML.AsStr(),
						json!({ "handle": handle, "html": StoredHTML }),
					);
				},

				_ => {},
			}
		},

		None => {},
	}

	Ok(())
}
