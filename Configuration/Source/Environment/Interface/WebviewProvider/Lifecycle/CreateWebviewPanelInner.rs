//! # LibraryMountain::Environment::Interface::WebviewProvider::Lifecycle::CreateWebviewPanelInner: creates the webview window, stores its state, installs the listener and emits `WebviewCreated`

/// Creates the webview window, stores its state, installs the listener and
/// emits `WebviewCreated`.
pub(crate) async fn Fn(
	env: &MountainEnvironment,

	extension_data_value: Value,

	view_type: String,

	title: String,

	_show_options_value: Value,

	panel_options_value: Value,

	content_options_value: Value,
) -> Result<String, Error_Common::ErrorCommon> {
	let handle = Hosted::Identity::UUID::Mint();

	let ExtensionIdentifier = M!(extension_data_value
		|> Key("id")
		|> Texted
		|> Map(str::to_string)
		|> Default);

	let CachedHTML = super::super::Cache::Get(&ExtensionIdentifier, &view_type);

	let ThemeKind = super::super::Theme::Kind::Fn(env).await;

	dev_log!(
		"extensions",
		"[WebviewProvider] Creating WebviewPanel with handle: {}, viewType: {}",
		handle,
		view_type
	);

	// Parse content options to ensure security settings

	let state = WebviewStateDTO {
		ContentOptions: {
			let Eliminated: Webview::DTO::WebviewDTORow =
				serde_json::from_value(content_options_value.clone()).map_err(
					|error| {
						Error_Common::ErrorCommon::InvalidArgument {
							ArgumentName: "ContentOptions".into(),
							Reason: error.to_string(),
						}
					},
				)?;

			Eliminated
		},

		ExtensionIdentifier: ExtensionIdentifier.clone(),

		Handle: handle.clone(),

		HTML: String::new(),

		IsActive: true,

		IsVisible: true,

		PanelOptions: panel_options_value.clone(),

		Ready: false,

		SideCarIdentifier: "cocoon-main".to_string(),

		Title: title.clone(),

		ViewType: view_type.clone(),
	};

	// Store the initial webview state.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	{
		let _ = env
			.ApplicationState
			.Feature
			.Webviews
			.ActiveWebviews
			.insert(handle.clone(), state);
	}

	#[cfg(feature = "ReactorSurfaceState")]
	{
		env.ApplicationState
			.Feature
			.Webviews
			.AddOrUpdate(handle.clone(), state)
			.await;
	}

	// Create a new Tauri window for this webview with security settings.
	// Use the localhost plugin URL (http://localhost:PORT/Mountain/WebviewHost.html)
	// so the webview's scripts are served by the same localhost plugin as the
	// main window. WebviewURL::App("WebviewHost.html") routes through
	// tauri::manager which has no assets when frontendDist is null.
	let title_clone = title.clone();

	let WebviewsForNavigation = env.ApplicationState.Feature.Webviews.clone();

	let HandleForNavigation = handle.clone();

	let WebviewHostURL =
		crate::IPC::WindServiceHandlers::Shared::Utilities::Path::LocalhostURL::Get::Fn()
			.map(|Base| format!("{}/Mountain/WebviewHost", Base))
			.unwrap_or_else(|| {
				"http://localhost:15536/Mountain/WebviewHost".to_string()
			});

	// Precompiled template + textual JSON substitution: avoid the OXC
	// parse/bind/emit pipeline (`Script::Bind`) on every webview-panel
	// creation. `__LAND_INITIAL_STATE__` appears only in expression position
	// in InitialState.ts; the assigned `window.__WEBVIEW_INITIAL_STATE__`
	// property has a different name and stays untouched.
	let InitialState = json!({
		"CachedHTML": CachedHTML.clone().unwrap_or_default(),
		"Handle": handle,
		"Theme": ThemeKind,
		"Title": title_clone,
		"ViewType": view_type
	});

	let InitialStateScript =
		Script!("Environment/Interface/WebviewProvider/InitialState").replace(
			"__LAND_INITIAL_STATE__",
			&serde_json::to_string(&InitialState)
				.unwrap_or_else(|_| String::from("null")),
		);

	let WebviewWindow = WebviewNative::Configure::Fn(
		WebviewWindowBuilder::new(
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
		.on_navigation(move |URL| {
			super::super::Runtime::IsNavigationAllowed::Fn(
				&WebviewsForNavigation,
				&HandleForNavigation,
				URL,
			)
		})
		.initialization_script(&InitialStateScript),
	)
	.build()
	.map_err(|error| {
		dev_log!(
			"extensions",
			"error: [WebviewProvider] Failed to create Webview window: {}",
			error
		);

		Error_Common::ErrorCommon::UserInterfaceInteraction {
			Reason: error.to_string(),
		}
	})?;

	// Extension webviews are app surfaces too: WebView2's native browser
	// shortcuts (Print/Reload/Find) and default context menus stay off.
	WebviewNative::Harden::Fn(&WebviewWindow);

	// Runtime state and the visibility monitor that pauses the content script
	// when the panel is hidden.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	{
		super::super::Runtime::EnsureRuntime::Fn(env, &handle);

		super::super::Runtime::StartVisibilityMonitor::Fn(
			env,
			handle.clone(),
			WebviewWindow.clone(),
		);
	}

	#[cfg(feature = "ReactorSurfaceState")]
	{
		super::super::Runtime::EnsureRuntime::Fn(env, &handle).await;

		super::super::Runtime::StartVisibilityMonitor::Fn(
			env,
			handle.clone(),
			WebviewWindow.clone(),
		)
		.await;
	}

	// Setup message listener for this Webview
	crate::Environment::Interface::WebviewProvider::Support::Messaging::Listener::SetupWebviewMessageListenerImpl::Fn(env, handle.clone()).await?;

	// Re-serve the last content for this (extension, view type) pair so a
	// reopened panel paints immediately while the extension re-renders.
	if let Some(CachedHTML) = CachedHTML {
		if !CachedHTML.is_empty() {
			#[cfg(not(feature = "ReactorSurfaceState"))]
			let _ = env
				.ApplicationState
				.Feature
				.Webviews
				.SetHTML(&handle, CachedHTML.clone());

			#[cfg(feature = "ReactorSurfaceState")]
			let _ = env
				.ApplicationState
				.Feature
				.Webviews
				.SetHTML(&handle, CachedHTML.clone())
				.await;

			M!(WebviewWindow.emit::<Value>(
				SkyEvent::Enum::WebviewSetHTML.AsStr(),

				json!({ "handle": handle, "html": CachedHTML }),
			) |> Best_Effort(|Error| crate::dev_log!(
					"ipc",

					"warn: [SkyEmit] window emit failed: {:?}",

					Error
				)));
		}
	}

	// Notify frontend about Webview creation
	env.ApplicationHandle
		.emit::<Value>(
			SkyEvent::Enum::WebviewCreated.AsStr(),

			json!({ "Handle": handle.clone(), "Title": title_clone, "ViewType": view_type.clone() }),
		)
		.map_err(|error| {
			Error_Common::ErrorCommon::IPCError { Description:format!("Failed to emit Webview creation event: {}", error) }
		})?;

	Ok(handle)
}

use Common::{Error::Common as Error_Common, IPC::SkyEvent, Webview};
use serde_json::{Value, json};
use tauri::{Emitter, Manager, WebviewWindowBuilder};

use crate::{
	ApplicationState::DTO::Surface::WebviewStateDTO::SurfaceWebviewStateDTO as WebviewStateDTO,
	Binary::Build::Support::WebviewNative,
	dev_log,
};
use super::super::super::super::super::{
	MountainEnvironment::MountainEnvironment,
	Utility,
};
