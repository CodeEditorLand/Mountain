//! # LibraryMountain::Environment::Core::OrphanProvider::Contract::ImplURIHandler: stores a URI handler for `Scheme` under `ProviderHandle`

#[async_trait]
impl URIHandler::SurfaceURIHandler for MountainEnvironment {
	/// Stores a URI handler for `Scheme` under `ProviderHandle`.
	async fn RegisterURIHandler(
		&self,

		Scheme: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<u32, Error_Common::ErrorCommon> {
		#[cfg(not(feature = "ReactorRegistry"))]
		let Handle = self.ApplicationState.GetNextProviderHandle();

		#[cfg(feature = "ReactorRegistry")]
		let Handle = self.ApplicationState.GetNextProviderHandle().await;

		crate::MainThreadWrite!(
			self.ApplicationState.Feature.MainThread.Services.URIOpeners,
			Insert(
				format!("uriHandler:{}", Handle),
				json!({
					"handle": Handle,
					"kind": "uriHandler",
					"providerHandle": ProviderHandle,
					"scheme": Scheme,
					"sideCarIdentifier": SideCarIdentifier,
				}),
			)
		);

		Ok(Handle)
	}

	/// Removes the URI handler registered under `Handle`.
	async fn UnregisterURIHandler(
		&self,

		Handle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		crate::MainThreadWrite!(
			self.ApplicationState.Feature.MainThread.Services.URIOpeners,
			Remove(&format!("uriHandler:{}", Handle))
		);

		Ok(())
	}

	/// Stores an external URI opener registration keyed by `OpenerID`.
	async fn RegisterExternalURIOpener(
		&self,

		OpenerID: String,

		Schemes: Vec<String>,

		ProviderHandle: u32,

		SideCarIdentifier: String,

		Options: Option<Value>,
	) -> Result<(), Error_Common::ErrorCommon> {
		crate::MainThreadWrite!(
			self.ApplicationState.Feature.MainThread.Services.URIOpeners,
			Insert(
				OpenerID.clone(),
				json!({
					"extensionId": SideCarIdentifier,
					"id": OpenerID,
					"kind": "externalUriOpener",
					"options": Options,
					"providerHandle": ProviderHandle,
					"schemes": Schemes,
				}),
			)
		);

		Ok(())
	}

	/// Removes the external URI opener identified by `OpenerID`.
	async fn UnregisterExternalURIOpener(
		&self,

		OpenerID: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		crate::MainThreadWrite!(
			self.ApplicationState.Feature.MainThread.Services.URIOpeners,
			Remove(&OpenerID)
		);

		Ok(())
	}

	/// Opens `URI` through the host's OS opener.
	async fn OpenExternal(
		&self,

		URI: Url,

		Options: Option<Value>,
	) -> Result<bool, Error_Common::ErrorCommon> {
		<MountainEnvironment as Common::Environment::Values::EnvironmentValues>::OpenExternal(
			self,

			URI,

			Options,
		)
		.await
	}

	/// Resolves `URI` through the host's environment values implementation.
	async fn AsExternalURI(
		&self,

		URI: Url,
	) -> Result<Url, Error_Common::ErrorCommon> {
		<MountainEnvironment as Common::Environment::Values::EnvironmentValues>::AsExternalURI(
			self, URI,
		)
		.await
	}
}

use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;
use Common::{
	Decoration,
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
	Progress,
	Terminal,
	URIHandler,
};

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};
