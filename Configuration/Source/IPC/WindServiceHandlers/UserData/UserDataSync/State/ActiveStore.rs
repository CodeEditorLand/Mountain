//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::State::ActiveStore: the store Land product.json advertises, or `None`

/// The store Land product.json advertises, or `None`.
pub fn Fn() -> Option<StoreConfiguration> {
	let Product = super::Product::Fn()?;

	let Store = Product.get("configurationSync.store")?.as_object()?;

	let Url = Store.get("url").and_then(Value::as_str)?;

	let Providers = Store
		.get("authenticationProviders")
		.and_then(Value::as_object)
		.map(|Providers| {
			Providers
				.iter()
				.filter(|(_, Provider)| {
					Provider.get("scopes").map(Value::is_array).unwrap_or(false)
				})
				.map(|(Id, _)| Id.clone())
				.collect::<Vec<_>>()
		})
		.unwrap_or_default();

	Some(StoreConfiguration {
		CanSwitch: Store
			.get("canSwitch")
			.and_then(Value::as_bool)
			.unwrap_or(false),

		InsidersUrl: Store
			.get("insidersUrl")
			.and_then(Value::as_str)
			.unwrap_or(Url)
			.to_string(),

		Providers,

		StableUrl: Store
			.get("stableUrl")
			.and_then(Value::as_str)
			.unwrap_or(Url)
			.to_string(),

		Url: Url.to_string(),
	})
}

use serde_json::Value;

use super::StoreConfiguration;
