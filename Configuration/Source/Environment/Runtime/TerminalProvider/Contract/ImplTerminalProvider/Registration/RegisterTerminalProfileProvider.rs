//! # LibraryMountain::Environment::Runtime::TerminalProvider::Contract::ImplTerminalProvider::Registration::RegisterTerminalProfileProvider: registers a terminal profile provider under `ProviderHandle` in the shared provider registry (`ProviderType::TerminalProfile`)

/// Registers a terminal profile provider under `ProviderHandle` in the
/// shared provider registry (`ProviderType::TerminalProfile`).
pub(crate) async fn Fn(
	Environment: &MountainEnvironment,

	ProviderHandle: u32,

	SideCarIdentifier: String,
) -> Result<(), Error_Common::ErrorCommon> {
	RequireProviderHandle(ProviderHandle)?;

	let Registration = ProviderRegistrationDTO {
		ExtensionIdentifier: json!({}),

		Handle: ProviderHandle,

		Options: None,

		ProviderType: ProviderType::DTOProviderType::TerminalProfile,

		Selector: json!({ "handle": ProviderHandle }),

		SideCarIdentifier,
	};

	#[cfg(not(feature = "ReactorExtensionState"))]
	Environment.ApplicationState
		.Extension
		.ProviderRegistration
		.RegisterProvider(ProviderHandle, Registration);

	#[cfg(feature = "ReactorExtensionState")]
	Environment.ApplicationState
		.Extension
		.ProviderRegistration
		.RegisterProvider(ProviderHandle, Registration)
		.await;

	Ok(())
}

use Common::Error::Common as Error_Common;
use Common::LanguageFeature::DTO::ProviderType;
use serde_json::json;

use crate::ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO;
use crate::Environment::MountainEnvironment::MountainEnvironment;
use crate::Environment::Runtime::TerminalProvider::Profiles::Launch::RequireProviderHandle::Fn as RequireProviderHandle;
