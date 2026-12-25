//! # LibraryMountain::Environment::Core::OrphanProvider::Contract::ImplUriHandler: leaf

#[async_trait]
impl UriHandler::Trait for MountainEnvironment {
	/// Stores a URI handler for `Scheme` under `ProviderHandle`.
	async fn RegisterUriHandler(
		&self,

		Scheme:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<u32, Error_Common::Enum> {
		let Handle = self.ApplicationState.GetNextProviderHandle();

		self.ApplicationState.Feature.MainThread.Services.UriOpeners.Insert(
			format!("uriHandler:{}", Handle),
			json!({
				"handle": Handle,
				"kind": "uriHandler",
				"providerHandle": ProviderHandle,
				"scheme": Scheme,
				"sideCarIdentifier": SideCarIdentifier,
			}),
		);

		Ok(Handle)
	}

	/// Removes the URI handler registered under `Handle`.
	async fn UnregisterUriHandler(
		&self,

		Handle:u32,
	) -> Result<(), Error_Common::Enum> {
		self.ApplicationState
			.Feature
			.MainThread
			.Services
			.UriOpeners
			.Remove(&format!("uriHandler:{}", Handle));

		Ok(())
	}

	/// Stores an external URI opener registration keyed by `OpenerID`.
	async fn RegisterExternalUriOpener(
		&self,

		OpenerID:String,

		Schemes:Vec<String>,

		ProviderHandle:u32,

		SideCarIdentifier:String,

		Options:Option<Value>,
	) -> Result<(), Error_Common::Enum> {
		self.ApplicationState.Feature.MainThread.Services.UriOpeners.Insert(
			OpenerID.clone(),
			json!({
				"extensionId": SideCarIdentifier,
				"id": OpenerID,
				"kind": "externalUriOpener",
				"options": Options,
				"providerHandle": ProviderHandle,
				"schemes": Schemes,
			}),
		);

		Ok(())
	}

	/// Removes the external URI opener identified by `OpenerID`.
	async fn UnregisterExternalUriOpener(
		&self,

		OpenerID:String,
	) -> Result<(), Error_Common::Enum> {
		self.ApplicationState
			.Feature
			.MainThread
			.Services
			.UriOpeners
			.Remove(&OpenerID);

		Ok(())
	}

	/// Opens `URI` through the host's OS opener.
	async fn OpenExternal(
		&self,

		URI:Url,

		Options:Option<Value>,
	) -> Result<bool, Error_Common::Enum> {
		<MountainEnvironment as Common::Environment::Values::Trait>::OpenExternal(
			self,

			URI,

			Options,
		)
		.await
	}

	/// Resolves `URI` through the host's environment values implementation.
	async fn AsExternalUri(&self, URI:Url) -> Result<Url, Error_Common::Enum> {
		<MountainEnvironment as Common::Environment::Values::Trait>::AsExternalUri(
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
	UriHandler,
};

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};
