//! # LibraryMountain::RPC::Cocoon::CocoonService::RegisterProviderWithOptions: provider registration

impl CocoonCocoonService {
	/// Registers a language feature provider and persists the sender's
	/// registration options (semantic-token legend, trigger characters, edit
	/// kinds, ...) when one was supplied.
	pub(in super::super) fn RegisterProviderWithOptions(
		&self,

		handle: u32,

		provider_type: ProviderType::DTOProviderType,

		language_selector: &str,

		extension_id: &str,

		options: Option<Value>,
	) {
		// SideCarIdentifier = "cocoon-main" so FeatureMethods::invoke_provider
		// can route back via
		// Vine::Client::Dispatch::SendRequest::Fn("cocoon-main", ...).
		// Selector stored as array so
		// `ProviderLookup::Lookup::GetMatchingProvider::Fn`'s
		// `.as_array()` call finds the language entry: [{ "language":
		// "typescript" }].
		let dto = ProviderRegistrationDTO {
			ExtensionIdentifier: json!(extension_id),

			Handle: handle,

			Options: options,

			ProviderType: provider_type,

			Selector: json!([{ "language": language_selector }]),

			SideCarIdentifier: "cocoon-main".to_string(),
		};

		#[cfg(not(feature = "ReactorExtensionState"))]
		self.Environment
			.ApplicationState
			.Extension
			.ProviderRegistration
			.RegisterProvider(handle, dto);

		#[cfg(feature = "ReactorExtensionState")]
		self.Environment
			.ApplicationState
			.Extension
			.ProviderRegistration
			.RegisterProviderDetached(handle, dto);

		dev_log!(
			"cocoon",
			"[CocoonService] Provider {:?} registered: handle={}, language={}",
			provider_type,
			handle,
			language_selector
		);
	}
}

use serde_json::{Value, json};
use Common::LanguageFeature::DTO::ProviderType;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	dev_log,
};
use super::super::CocoonCocoonService;
