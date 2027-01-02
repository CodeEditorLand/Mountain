//! # LibraryMountain::Environment::Core::OrphanProvider::Contract::ImplDecoration: registers the ext-host file-decoration provider under `ProviderHandle`

#[async_trait]
impl Decoration::ContractDecoration for MountainEnvironment {
	/// Registers the ext-host file-decoration provider under `ProviderHandle`.
	async fn RegisterFileDecorationProvider(
		&self,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		let Registration = ProviderRegistrationDTO {
			ExtensionIdentifier: json!(SideCarIdentifier.clone()),

			Handle: ProviderHandle,

			Options: None,

			ProviderType: ProviderType::DTOProviderType::FileDecoration,

			Selector: json!([{ "language": "*" }]),

			SideCarIdentifier,
		};

		#[cfg(not(feature = "ReactorExtensionState"))]
		self.ApplicationState
			.Extension
			.ProviderRegistration
			.RegisterProvider(ProviderHandle, Registration);

		#[cfg(feature = "ReactorExtensionState")]
		self.ApplicationState
			.Extension
			.ProviderRegistration
			.RegisterProvider(ProviderHandle, Registration)
			.await;

		Ok(())
	}

	/// Removes the file-decoration provider registered under `ProviderHandle`.
	async fn UnregisterFileDecorationProvider(
		&self,

		ProviderHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		#[cfg(not(feature = "ReactorExtensionState"))]
		self.ApplicationState
			.Extension
			.ProviderRegistration
			.UnregisterProvider(ProviderHandle);

		#[cfg(feature = "ReactorExtensionState")]
		self.ApplicationState
			.Extension
			.ProviderRegistration
			.UnregisterProvider(ProviderHandle)
			.await;

		Ok(())
	}

	/// Asks the matching `FileDecoration` provider for `ResourceURI`.
	async fn ProvideFileDecoration(
		&self,

		ResourceURI: Url,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		<MountainEnvironment as Common::LanguageFeature::Registry::ContractRegistryTrait>::ProvideFileDecoration(
			self,

			ResourceURI,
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
