//! # LibraryMountain::Environment::LanguageFeatureProvider::FeatureMethods::Hierarchy: hierarchy provider resolution and forwarding
//!
//! ## Contract
//!
//! - `Request(<Environment>, <ProviderType>, <Item>, <Method>) ->
//!   Result<Option<Value>, Error_Common::Enum>`: reads the `sessionId` and
//!   `itemId` strings (`_sessionId`/`_itemId` accepted first) and the optional
//!   provider `handle` from the item DTO; resolves the registration by that
//!   handle when it is registered for `<ProviderType>`, otherwise resolves the
//!   item's `uri`/`resource` and asks `ProviderLookup::GetMatchingProvider`;
//!   invokes `<Method>` with `[handle, sessionId, itemId]`.
//! - `MUST` send `[handle, sessionId, itemId]` as strings so Cocoon's
//!   `HierarchyArgsOf` accepts the call (mechanism: `Value::String`).
//! - `MUST` reconcile the lifecycle against the live `LanguageProviders` map
//!   before resolving the handle and ensure a lifecycle provider entry for a
//!   handle-resolved registration, so RPC-boundary registrations that bypass
//!   `Registration::RegisterProvider` stay consistent with `$release*`.
//! - Refuses a missing session id, item id, provider or parseable URI by
//!   returning `Ok(None)` (mechanism: `let ... else` and `match`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not validate that the item belongs to the resolved provider's
//!   document; a handle wins over the URI lookup.
//! - A numeric session/item id is stringified; other non-string shapes are
//!   refused as missing.
//! - Does not deserialise the reply; the caller owns the DTO shape.

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};
use serde_json::Value;
use url::Url;

use crate::ApplicationState::DTO::ProviderRegistrationDTO::ProviderRegistrationDTO;

/// Reads a non-empty string or numeric id from `Value`.
fn TextOf(Value:&Value) -> Option<String> {
	match Value {
		Value::String(Text) if !Text.is_empty() => Some(Text.clone()),

		Value::Number(Number) => Some(Number.to_string()),

		_ => None,
	}
}

/// Parses a URI string or `UriComponents` object into a URL.
fn UrlOf(Value:&Value) -> Option<Url> {
	let Text = match Value {
		Value::String(Text) => Text.clone(),

		Value::Object(Object) => {
			if let Some(External) =
				Object.get("external").and_then(Value::as_str)
			{
				External.to_string()
			} else if let Some(Value_) =
				Object.get("value").and_then(Value::as_str)
			{
				Value_.to_string()
			} else {
				let Scheme = Object
					.get("scheme")
					.and_then(Value::as_str)
					.unwrap_or("file");

				let Authority = Object
					.get("authority")
					.and_then(Value::as_str)
					.unwrap_or("");

				let Path =
					Object.get("path").and_then(Value::as_str).unwrap_or("");

				format!("{}://{}{}", Scheme, Authority, Path)
			}
		},

		_ => return None,
	};

	match Text.is_empty() {
		true => None,

		false => Url::parse(&Text).ok(),
	}
}

/// Resolves the provider for a hierarchy item and forwards `[handle,
/// sessionId, itemId]` to `Method`.
///
/// # Errors
///
/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
pub(super) async fn Request(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Provider:ProviderType::Enum,

	Item:&Value,

	Method:&str,
) -> Result<Option<Value>, Error_Common::Enum> {
	super::super::ProviderLookup::ReconcileLifecycle(Environment);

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
					super::super::ProviderLookup::GetMatchingProvider(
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

	if let Some(Kind) = super::super::Lifecycle::Kind::FromProvider(Provider) {
		super::super::Lifecycle::EnsureProvider(Registration.Handle, Kind);
	}

	super::Forward::Request_Registration(
		Environment,
		&Registration,
		Method,
		vec![Value::String(SessionId), Value::String(ItemId)],
	)
	.await
}
