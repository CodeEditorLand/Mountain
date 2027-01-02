//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Hierarchy::Request: resolves the provider for a hierarchy item and forwards `[handle, sessionId, itemId]` to `Method`

/// Resolves the provider for a hierarchy item and forwards `[handle,
/// sessionId, itemId]` to `Method`.
///
/// # Errors
///
/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	Provider: ProviderType::DTOProviderType,

	Item: &Value,

	Method: &str,
) -> Result<Option<Value>, Error_Common::ErrorCommon> {
	super::super::super::super::super::ProviderLookup::Lookup::ReconcileLifecycle::Fn(Environment);

	let SessionID = Item
		.get("_sessionId")
		.and_then(TextOf)
		.or_else(|| Item.get("sessionId").and_then(TextOf));

	let (Some(SessionID), Some(ItemID)) = (
		SessionID,
		Item.get("_itemId")
			.and_then(TextOf)
			.or_else(|| Item.get("itemId").and_then(TextOf)),
	) else {
		return Ok(None);
	};

	let Handle = Item.get("handle").and_then(|Value| {
		match Value {
			Value::Number(Number) => Number.as_u64(),

			Value::String(Text) => Text.parse::<u64>().ok(),

			_ => None,
		}
	});

	let ByHandle: Option<ProviderRegistrationDTO> = Handle
		.and_then(|Handle| u32::try_from(Handle).ok())
		.and_then(|Handle| {
			Environment
				.ApplicationState
				.Extension
				.ProviderRegistration
				.GetProvider(Handle)
		})
		.filter(|Registration| Registration.ProviderType == Provider);

	let Registration = match ByHandle {
		Some(Registration) => Some(Registration),

		None => {
			let URI = Item
				.get("uri")
				.and_then(URLOf)
				.or_else(|| Item.get("resource").and_then(URLOf));

			match URI {
				Some(URI) => {
					super::super::super::super::super::ProviderLookup::Lookup::GetMatchingProvider::Fn(
						Environment,

						&URI,

						Provider,
					)
					.await?
				},

				None => None,
			}
		},
	};

	let Some(Registration) = Registration else {
		#[cfg(feature = "ReactorProviders")]
		crate::Environment::Language::ReactorProviders::Proactor::Runtime::Runtime::Shared()
			.MissingProvider(Provider)?;

		return Ok(None);
	};

	if let Some(Kind) = super::super::super::super::super::Lifecycle::Types::Kind::TypesKindEnum::FromProvider(Provider) {
		super::super::super::super::super::Lifecycle::EnsureProvider(Registration.Handle, Kind);
	}

	super::super::Forward::Request_Registration::Fn(
		Environment,
		&Registration,
		Method,
		vec![Value::String(SessionID), Value::String(ItemID)],
	)
	.await
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};
use serde_json::Value;
use url::Url;

use crate::ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO;
use super::{TextOf::Fn as TextOf, URLOf::Fn as URLOf};
