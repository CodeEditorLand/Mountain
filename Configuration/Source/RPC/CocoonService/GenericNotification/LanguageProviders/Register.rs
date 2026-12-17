//! Register a language feature provider by handle, selector, extension.
use CommonLibrary::LanguageFeature::DTO::ProviderType;
use serde_json::Value;

use crate::RPC::CocoonService::CocoonServiceImpl;

pub fn Fn(
	Params:Value,

	Service:&CocoonServiceImpl,

	ProvType:ProviderType::Enum,
) {
	let Handle = M!(Numbered(Params, "handle", 0)) as u32;

	let Selector = M!(Texted(Params, "language_selector", "*"));

	let ExtID = M!(Texted(Params, "extension_id", ""));

	Service.RegisterProvider(Handle, ProvType, Selector, ExtID);
}
