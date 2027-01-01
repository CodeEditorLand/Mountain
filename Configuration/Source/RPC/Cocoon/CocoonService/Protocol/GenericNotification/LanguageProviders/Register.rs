//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::LanguageProviders::Register: register provider
//!
//! ## Contract
//!
//! - `Fn(Params, Service, ProvType)`: reads `handle` (default `0`),
//!   `language_selector` (default `"*"`) and `extension_id` (default empty)
//!   from `Params` and calls `Service.RegisterProviderWithOptions(Handle,
//!   ProvType, Selector, ExtID, Options)`. `Options` is the payload's `options`
//!   object when present, otherwise the whole object payload, so semantic-token
//!   legends, trigger characters and edit kinds survive the snake-case
//!   registration path.
//! - `MUST` default missing or mistyped fields to `0`, `"*"` and the empty
//!   string (mechanism: `Numbered`/`Texted` + `Or(...)`).
//!
//! ## Limits
//!
//! - Does not report registration failures: `Struct::RegisterProvider` returns
//!   `()`.

/// Registers a language feature provider with the Cocoon service.
pub fn Fn(
	Params: Value,

	Service: &CocoonCocoonService,

	ProvType: ProviderType::DTOProviderType,
) {
	let Options = match &Params {
		Value::Object(Object) => {
			Object
				.get("options")
				.cloned()
				.filter(|Each| !Each.is_null())
				.or_else(|| Some(Params.clone()))
		},

		_ => None,
	};

	Service.RegisterProviderWithOptions(
		M!(Params |> Key("handle") |> Numbered |> Or(0)) as u32,
		ProvType,
		M!(Params |> Key("language_selector") |> Texted |> Or("*")),
		M!(Params |> Key("extension_id") |> Texted |> Or("")),
		Options,
	);
}

use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;

use crate::RPC::CocoonService::CocoonCocoonService;
