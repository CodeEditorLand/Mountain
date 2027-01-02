//! # LibraryMountain::Environment::Interface::WebviewProvider::Contract::ImplWebviewProvider: creates a new Webview panel with proper security isolation

#[async_trait]
impl Webview::Provider::WebviewProviderTrait for MountainEnvironment {
	/// Creates a new Webview panel with proper security isolation.
	async fn CreateWebviewPanel(
		&self,

		extension_data_value: Value,

		view_type: String,

		title: String,

		_show_options_value: Value,

		panel_options_value: Value,

		content_options_value: Value,
	) -> Result<String, Error_Common::ErrorCommon> {
		Lifecycle::CreateWebviewPanelImpl::Fn(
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

		handle: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		Lifecycle::DisposeWebviewPanelImpl::Fn(self, handle).await
	}

	/// Reveals (shows and focuses) a Webview panel.
	async fn RevealWebviewPanel(
		&self,

		handle: String,

		_show_options_value: Value,
	) -> Result<(), Error_Common::ErrorCommon> {
		Lifecycle::RevealWebviewPanelImpl::Fn(self, handle, _show_options_value)
			.await
	}

	/// Sets Webview options (title, icon, etc.).
	async fn SetWebviewOptions(
		&self,

		handle: String,

		options_value: Value,
	) -> Result<(), Error_Common::ErrorCommon> {
		Configuration::SetWebviewOptionsImpl::Fn(self, handle, options_value)
			.await
	}

	/// Sets the HTML content of a Webview.
	async fn SetWebviewHTML(
		&self,

		handle: String,

		html: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		Configuration::SetWebviewHTMLImpl::Fn(self, handle, html).await
	}

	/// Posts a message to a Webview with proper error handling.
	async fn PostMessageToWebview(
		&self,

		handle: String,

		message: Value,
	) -> Result<bool, Error_Common::ErrorCommon> {
		Messaging::Post::PostMessageToWebviewImpl::Fn(self, handle, message)
			.await
	}

	/// Records a webview panel serializer in
	/// `Feature.Webviews.Serializers` and emits
	/// `sky://webview/registerSerializer`.
	async fn RegisterWebviewPanelSerializer(
		&self,

		ViewType: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,

		Options: Option<Value>,
	) -> Result<(), Error_Common::ErrorCommon> {
		if ViewType.is_empty() {
			return Err(Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "ViewType".into(),
				Reason: "A webview panel serializer requires a non-empty view \
				        type"
					.into(),
			});
		}

		let EffectiveHandle = match ProviderHandle {
			#[cfg(not(feature = "ReactorRegistry"))]
			0 => self.ApplicationState.GetNextProviderHandle(),

			#[cfg(feature = "ReactorRegistry")]
			0 => self.ApplicationState.GetNextProviderHandle().await,

			Handle => Handle,
		};

		let PreviousHandle = self
			.ApplicationState
			.Feature
			.Webviews
			.GetSerializer(&ViewType)
			.map(|Registration| Registration.Handle);

		#[cfg(not(feature = "ReactorSurfaceState"))]
		self.ApplicationState.Feature.Webviews.RegisterSerializer(
			ViewType.clone(),
			WebviewProviderRegistration {
				Handle: EffectiveHandle,
				Options: Options.clone(),
				Sidecar: SideCarIdentifier.clone(),
			},
		);

		#[cfg(feature = "ReactorSurfaceState")]
		self.ApplicationState
			.Feature
			.Webviews
			.RegisterSerializer(
				ViewType.clone(),
				WebviewProviderRegistration {
					Handle: EffectiveHandle,
					Options: Options.clone(),
					Sidecar: SideCarIdentifier.clone(),
				},
			)
			.await;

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
			.map_err(|Error| {
				Error_Common::ErrorCommon::IPCError {
					Description: format!(
						"Failed to emit webview serializer registration: {}",
						Error
					),
				}
			})
	}

	/// Records a webview view provider in `Feature.Webviews.ViewProviders`
	/// and emits `sky://webview/registerView`.
	async fn RegisterWebviewViewProvider(
		&self,

		ViewID: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,

		Options: Option<Value>,
	) -> Result<(), Error_Common::ErrorCommon> {
		if ViewID.is_empty() {
			return Err(Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "ViewID".into(),
				Reason: "A webview view provider requires a non-empty view id"
					.into(),
			});
		}

		let EffectiveHandle = match ProviderHandle {
			#[cfg(not(feature = "ReactorRegistry"))]
			0 => self.ApplicationState.GetNextProviderHandle(),

			#[cfg(feature = "ReactorRegistry")]
			0 => self.ApplicationState.GetNextProviderHandle().await,

			Handle => Handle,
		};

		let PreviousHandle = self
			.ApplicationState
			.Feature
			.Webviews
			.GetViewProvider(&ViewID)
			.map(|Registration| Registration.Handle);

		#[cfg(not(feature = "ReactorSurfaceState"))]
		self.ApplicationState.Feature.Webviews.RegisterViewProvider(
			ViewID.clone(),
			WebviewProviderRegistration {
				Handle: EffectiveHandle,
				Options: Options.clone(),
				Sidecar: SideCarIdentifier.clone(),
			},
		);

		#[cfg(feature = "ReactorSurfaceState")]
		self.ApplicationState
			.Feature
			.Webviews
			.RegisterViewProvider(
				ViewID.clone(),
				WebviewProviderRegistration {
					Handle: EffectiveHandle,
					Options: Options.clone(),
					Sidecar: SideCarIdentifier.clone(),
				},
			)
			.await;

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
			.map_err(|Error| {
				Error_Common::ErrorCommon::IPCError {
					Description: format!(
						"Failed to emit webview view registration: {}",
						Error
					),
				}
			})
	}

	/// Removes a webview view provider from `Feature.Webviews.ViewProviders`
	/// and emits `sky://webview/unregisterView`.
	async fn UnregisterWebviewViewProvider(
		&self,

		ViewID: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		if ViewID.is_empty() {
			return Err(Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "ViewID".into(),
				Reason: "A webview view unregistration requires a non-empty \
				        view id"
					.into(),
			});
		}

		#[cfg(not(feature = "ReactorSurfaceState"))]
		let Removed = self
			.ApplicationState
			.Feature
			.Webviews
			.UnregisterViewProvider(&ViewID);

		#[cfg(feature = "ReactorSurfaceState")]
		let Removed = self
			.ApplicationState
			.Feature
			.Webviews
			.UnregisterViewProvider(&ViewID)
			.await;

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
			.map_err(|Error| {
				Error_Common::ErrorCommon::IPCError {
					Description: format!(
						"Failed to emit webview view unregistration: {}",
						Error
					),
				}
			})
	}

	/// Removes a webview panel serializer and emits
	/// `sky://webview/unregisterSerializer`. An unknown view type is still
	/// emitted with `known: false` and a `null` provider handle.
	async fn UnregisterWebviewPanelSerializer(
		&self,

		ViewType: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		if ViewType.is_empty() {
			return Err(Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "ViewType".into(),
				Reason: "A webview panel serializer requires a non-empty view \
				        type"
					.into(),
			});
		}

		#[cfg(not(feature = "ReactorSurfaceState"))]
		let Removed = self
			.ApplicationState
			.Feature
			.Webviews
			.UnregisterSerializer(&ViewType);

		#[cfg(feature = "ReactorSurfaceState")]
		let Removed = self
			.ApplicationState
			.Feature
			.Webviews
			.UnregisterSerializer(&ViewType)
			.await;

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
			.map_err(|Error| {
				Error_Common::ErrorCommon::IPCError {
					Description: format!(
						"Failed to emit webview serializer unregistration: {}",
						Error
					),
				}
			})
	}

	/// Pauses or resumes a panel's content script.
	async fn SetWebviewPaused(
		&self,

		Handle: String,

		Paused: bool,
	) -> Result<(), Error_Common::ErrorCommon> {
		if !self.ApplicationState.Feature.Webviews.Contains(&Handle) {
			return Err(Error_Common::ErrorCommon::WebviewNotFound { Handle });
		}

		let Now = Hosted::Time::Now_Millis::Fn();

		#[cfg(not(feature = "ReactorSurfaceState"))]
		// swallow-policy: justified: UpdateRuntime answers whether the webview
		// runtime entry existed; not a failure
		let _ = self.ApplicationState.Feature.Webviews.UpdateRuntime(
			&Handle,
			|State| {
				State.Paused = Paused;

				State.Performance.LastActivityAtMs = Now;

				if Paused {
					State.Performance.PauseStartedAtMs = Now;
				} else if State.Performance.PauseStartedAtMs > 0 {
					State.Performance.PausedDurationMs = State
						.Performance
						.PausedDurationMs
						.saturating_add(Now.saturating_sub(
							State.Performance.PauseStartedAtMs,
						));

					State.Performance.PauseStartedAtMs = 0;
				}
			},
		);

		#[cfg(feature = "ReactorSurfaceState")]
		// swallow-policy: justified: UpdateRuntime answers whether the webview
		// runtime entry existed; not a failure
		let _ = self
			.ApplicationState
			.Feature
			.Webviews
			.UpdateRuntime(&Handle, move |State| {
				State.Paused = Paused;

				State.Performance.LastActivityAtMs = Now;

				if Paused {
					State.Performance.PauseStartedAtMs = Now;
				} else if State.Performance.PauseStartedAtMs > 0 {
					State.Performance.PausedDurationMs = State
						.Performance
						.PausedDurationMs
						.saturating_add(Now.saturating_sub(
							State.Performance.PauseStartedAtMs,
						));

					State.Performance.PauseStartedAtMs = 0;
				}
			})
			.await;

		if let Some(Window) = self.ApplicationHandle.get_webview_window(&Handle)
		{
			Window
				.eval(if Paused {
					Runtime::PauseScript::Fn()
				} else {
					Runtime::ResumeScript::Fn()
				})
				.map_err(|Error| {
					Error_Common::ErrorCommon::UserInterfaceInteraction {
						Reason: format!(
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

		Handle: String,

		Offline: bool,
	) -> Result<(), Error_Common::ErrorCommon> {
		if !self.ApplicationState.Feature.Webviews.Contains(&Handle) {
			return Err(Error_Common::ErrorCommon::WebviewNotFound { Handle });
		}

		let Now = Hosted::Time::Now_Millis::Fn();

		#[cfg(not(feature = "ReactorSurfaceState"))]
		// swallow-policy: justified: UpdateRuntime answers whether the webview
		// runtime entry existed; not a failure
		let _ = self.ApplicationState.Feature.Webviews.UpdateRuntime(
			&Handle,
			|State| {
				State.Offline = Offline;

				State.Performance.LastActivityAtMs = Now;
			},
		);

		#[cfg(feature = "ReactorSurfaceState")]
		// swallow-policy: justified: UpdateRuntime answers whether the webview
		// runtime entry existed; not a failure
		let _ = self
			.ApplicationState
			.Feature
			.Webviews
			.UpdateRuntime(&Handle, move |State| {
				State.Offline = Offline;

				State.Performance.LastActivityAtMs = Now;
			})
			.await;

		if let Some(Window) = self.ApplicationHandle.get_webview_window(&Handle)
		{
			Window.eval(Runtime::OfflineScript::Fn(Offline)).map_err(
				|Error| {
					Error_Common::ErrorCommon::UserInterfaceInteraction {
						Reason: format!(
							"Failed to evaluate offline script: {}",
							Error
						),
					}
				},
			)?;
		}

		Ok(())
	}

	/// Assigns a panel to an explicit cluster, or clears the assignment.
	async fn SetWebviewCluster(
		&self,

		Handle: String,

		Cluster: Option<String>,
	) -> Result<(), Error_Common::ErrorCommon> {
		if !self.ApplicationState.Feature.Webviews.Contains(&Handle) {
			return Err(Error_Common::ErrorCommon::WebviewNotFound { Handle });
		}

		if let Some(Name) = &Cluster {
			if Name.is_empty() || Name.len() > 128 {
				return Err(Error_Common::ErrorCommon::InvalidArgument {
					ArgumentName: "Cluster".into(),
					Reason: "Cluster name must be between 1 and 128 bytes"
						.into(),
				});
			}
		}

		#[cfg(not(feature = "ReactorSurfaceState"))]
		// swallow-policy: justified: UpdateRuntime answers whether the webview
		// runtime entry existed; not a failure
		let _ = self.ApplicationState.Feature.Webviews.UpdateRuntime(
			&Handle,
			|State| {
				State.Cluster = Cluster;
			},
		);

		#[cfg(feature = "ReactorSurfaceState")]
		// swallow-policy: justified: UpdateRuntime answers whether the webview
		// runtime entry existed; not a failure
		let _ = self
			.ApplicationState
			.Feature
			.Webviews
			.UpdateRuntime(&Handle, move |State| {
				State.Cluster = Cluster;
			})
			.await;

		Ok(())
	}

	/// Registers a custom scheme in one panel's navigation allow-list.
	async fn RegisterWebviewCustomProtocol(
		&self,

		Handle: String,

		Scheme: String,

		Options: Value,
	) -> Result<(), Error_Common::ErrorCommon> {
		if !self.ApplicationState.Feature.Webviews.Contains(&Handle) {
			return Err(Error_Common::ErrorCommon::WebviewNotFound { Handle });
		}

		if !Runtime::IsValidProtocolScheme::Fn(&Scheme) {
			return Err(Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "Scheme".into(),
				Reason: format!(
					"'{Scheme}' is not a valid custom protocol scheme \
					 (lowercase [a-z][a-z0-9+.-]*, at most 32 bytes, not a \
					 reserved scheme)"
				),
			});
		}

		let _ = Options;

		#[cfg(not(feature = "ReactorSurfaceState"))]
		// swallow-policy: justified: UpdateRuntime answers whether the webview
		// runtime entry existed; not a failure
		let _ = self.ApplicationState.Feature.Webviews.UpdateRuntime(
			&Handle,
			|State| {
				if !State.CustomProtocols.iter().any(|Each| Each == &Scheme) {
					State.CustomProtocols.push(Scheme);
				}
			},
		);

		#[cfg(feature = "ReactorSurfaceState")]
		// swallow-policy: justified: UpdateRuntime answers whether the webview
		// runtime entry existed; not a failure
		let _ = self
			.ApplicationState
			.Feature
			.Webviews
			.UpdateRuntime(&Handle, move |State| {
				if !State.CustomProtocols.iter().any(|Each| Each == &Scheme) {
					State.CustomProtocols.push(Scheme);
				}
			})
			.await;

		Ok(())
	}

	/// Removes a custom scheme from one panel's navigation allow-list.
	async fn UnregisterWebviewCustomProtocol(
		&self,

		Handle: String,

		Scheme: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		if !self.ApplicationState.Feature.Webviews.Contains(&Handle) {
			return Err(Error_Common::ErrorCommon::WebviewNotFound { Handle });
		}

		#[cfg(not(feature = "ReactorSurfaceState"))]
		// swallow-policy: justified: UpdateRuntime answers whether the webview
		// runtime entry existed; not a failure
		let _ = self.ApplicationState.Feature.Webviews.UpdateRuntime(
			&Handle,
			|State| {
				State.CustomProtocols.retain(|Each| Each != &Scheme);
			},
		);

		#[cfg(feature = "ReactorSurfaceState")]
		// swallow-policy: justified: UpdateRuntime answers whether the webview
		// runtime entry existed; not a failure
		let _ = self
			.ApplicationState
			.Feature
			.Webviews
			.UpdateRuntime(&Handle, move |State| {
				State.CustomProtocols.retain(|Each| Each != &Scheme);
			})
			.await;

		Ok(())
	}

	/// Returns the runtime snapshot for one panel.
	async fn GetWebviewRuntime(
		&self,

		Handle: String,
	) -> Result<Value, Error_Common::ErrorCommon> {
		match self.ApplicationState.Feature.Webviews.GetRuntime(&Handle) {
			Some(State) => Ok(Runtime::RuntimeSnapshot::Fn(&State)),

			None => Err(Error_Common::ErrorCommon::WebviewNotFound { Handle }),
		}
	}

	/// Returns active panels grouped by cluster.
	async fn GetWebviewClusters(
		&self,
	) -> Result<Value, Error_Common::ErrorCommon> {
		let Clusters = self.ApplicationState.Feature.Webviews.GetClusters();

		let mut Object = serde_json::Map::new();

		for (Cluster, Handles) in Clusters {
			Object.insert(
				Cluster,
				Value::Array(Handles.into_iter().map(Value::String).collect()),
			);
		}

		Ok(Value::Object(Object))
	}

	/// Moves a panel's last HTML and runtime state from one handle to another.
	async fn MigrateWebviewSession(
		&self,

		FromHandle: String,

		ToHandle: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		if !self.ApplicationState.Feature.Webviews.Contains(&FromHandle) {
			return Err(Error_Common::ErrorCommon::WebviewNotFound {
				Handle: FromHandle,
			});
		}

		if !self.ApplicationState.Feature.Webviews.Contains(&ToHandle) {
			return Err(Error_Common::ErrorCommon::WebviewNotFound {
				Handle: ToHandle,
			});
		}

		if let Some(HTML) =
			self.ApplicationState.Feature.Webviews.GetHTML(&FromHandle)
		{
			#[cfg(not(feature = "ReactorSurfaceState"))]
			// swallow-policy: justified: SetHTML answers whether the webview
			// was present; not a failure
			let _ =
				self.ApplicationState.Feature.Webviews.SetHTML(&ToHandle, HTML);

			#[cfg(feature = "ReactorSurfaceState")]
			// swallow-policy: justified: SetHTML answers whether the webview
			// was present; not a failure
			let _ = self
				.ApplicationState
				.Feature
				.Webviews
				.SetHTML(&ToHandle, HTML)
				.await;
		}

		#[cfg(not(feature = "ReactorSurfaceState"))]
		let Migrated = self
			.ApplicationState
			.Feature
			.Webviews
			.MigrateRuntime(&FromHandle, &ToHandle);

		#[cfg(feature = "ReactorSurfaceState")]
		let Migrated = self
			.ApplicationState
			.Feature
			.Webviews
			.MigrateRuntime(&FromHandle, &ToHandle)
			.await;

		if Migrated {
			if let Some(Window) =
				self.ApplicationHandle.get_webview_window(&ToHandle)
			{
				// swallow-policy: justified: renderer window may already be
				// gone during resume; eval failure is an expected failure
				let _ = Window.eval(Runtime::ResumeScript::Fn());
			}
		}

		Ok(())
	}
}

use Common::{
	Error::Common as Error_Common,
	IPC::SkyEvent,
	Webview,
	Webview::Provider::WebviewProviderTrait as _,
};

use async_trait::async_trait;

use serde_json::Value;

use tauri::{Emitter, Manager};

use super::super::super::super::MountainEnvironment::MountainEnvironment;

use crate::ApplicationState::State::FeatureState::Surface::Webviews::WebviewProviderRegistration::WebviewsWebviewProviderRegistration as WebviewProviderRegistration;

use super::super::Support::Configuration;

use super::super::Support::Lifecycle;

use super::super::Support::Messaging;

use super::super::Support::Runtime;
