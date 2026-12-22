//! # LibraryMountain::RPC::CocoonService::GenericNotification::LanguageProviders::Register: register provider
//!
//! ## Contract
//!
//! - `Fn(Params, Service, ProvType)`: reads `handle` (default `0`),
//!   `language_selector` (default `"*"`) and `extension_id` (default empty)
//!   from `Params` and calls `Service.RegisterProvider(Handle, ProvType,
//!   Selector, ExtID)`.
//! - `MUST` default missing or mistyped fields to `0`, `"*"` and the empty
//!   string (mechanism: `Numbered`/`Texted` + `Or(...)`).
//!
//! ## Limits
//!
//! - Does not report registration failures:
//!   `CocoonServiceImpl::RegisterProvider` returns `()`.
use Common::LanguageFeature::DTO::ProviderType;

use serde_json::Value;

use crate::RPC::CocoonService::CocoonServiceImpl;

/// Registers a language feature provider with the Cocoon service.
pub fn Fn(
	Params:Value,

	Service:&CocoonServiceImpl,

	ProvType:ProviderType::Enum,
) {

	Service.RegisterProvider(
		M!(Params |> Key("handle") |> Numbered |> Or(0)) as u32,

		ProvType,

		M!(Params |> Key("language_selector") |> Texted |> Or("*")),

		M!(Params |> Key("extension_id") |> Texted |> Or("")),
	);
}
