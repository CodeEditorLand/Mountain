//! Register a language feature provider by handle, selector, extension.
use CommonLibrary::LanguageFeature::DTO::ProviderType;
use serde_json::Value;

use crate::RPC::CocoonService::CocoonServiceImpl;

pub fn Fn(
	Params:Value,

	Service:&CocoonServiceImpl,

	ProvType:ProviderType::Enum,
) {
	let Handle = M!(Params |> Key("handle") |> Numbered |> Or(0)) as u32;

	let Selector = M!(Params |> Key("language_selector") |> Texted |> Or("*"));

	let ExtID = M!(Params |> Key("extension_id") |> Texted |> Or(""));

	Service.RegisterProvider(Handle, ProvType, Selector, ExtID);
}
