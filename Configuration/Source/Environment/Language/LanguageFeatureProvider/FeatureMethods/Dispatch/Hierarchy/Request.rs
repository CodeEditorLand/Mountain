//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Hierarchy::Request: fn

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};
use serde_json::Value;
use url::Url;
use crate::ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO;

/// Resolves the provider for a hierarchy item and forwards `[handle,
/// sessionId, itemId]` to `Method`.
///
/// # Errors
///
/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
pub(in crate::Environment::Language::LanguageFeatureProvider::Support::FeatureMethods) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Provider:ProviderType::Enum,

	Item:&Value,

	Method:&str,
) -> Result<Option<Value>, Error_Common::Enum> {
	super::super::super::super::super::ProviderLookup::Lookup::ReconcileLifecycle::Fn(Environment);

	let SessionId = Item
		.get("_sessionId")
		.and_then(TextOf)
		.or_else(|| Item.get("sessionId").and_then(TextOf));

	let ItemId = Item
		.get("_itemId")
		.and_then(TextOf)
		.or_else(|| Item.get("itemId").and_then(TextOf));

	let (Some(SessionId), Some(ItemId)) = (SessionId, ItemId) else {
		return Ok(None);
	};

	let Handle = Item.get("handle").and_then(|Value| {
		match Value {
			Value::Number(Number) => Number.as_u64(),

			Value::String(Text) => Text.parse::<u64>().ok(),

			_ => None,
		}
	});

	let ByHandle:Option<ProviderRegistrationDTO> = Handle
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
				.and_then(UrlOf)
				.or_else(|| Item.get("resource").and_then(UrlOf));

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
		return Ok(None);
	};

	if let Some(Kind) = super::super::super::super::super::Lifecycle::Types::Kind::Enum::FromProvider(Provider) {
		super::super::super::super::super::Lifecycle::EnsureProvider(Registration.Handle, Kind);
	}

	super::super::Forward::Request_Registration::Fn(
		Environment,
		&Registration,
		Method,
		vec![Value::String(SessionId), Value::String(ItemId)],
	)
	.await
}
