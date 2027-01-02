//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::ProviderLookup::Native::Handle: dispatches a surface through the manual tile registry, the authored override table, the generated registry and the generic `Relay` tile

/// Dispatches a surface through the manual tile registry, the authored
/// override table (under `Surface_Override`, selected by `TileSet::First::Fn`),
/// the generated registry (`Native` replay), and finally the generic `Relay`
/// tile for a generated `Passthrough` row.
#[cfg(feature = "Surface_Generated")]
pub fn Fn(Surface: &str, Args: &str) -> Result<String, String> {
	if let Some(Result) = crate::Tile::Layer::Handle::Fn(Surface, Args) {
		return Result;
	}

	#[cfg(feature = "Surface_Override")]
	if matches!(
		crate::TileSet::First::Fn(Surface),
		Some(crate::TileSet::Layer::TileSetLayerEnum::Override)
	) {
		let Some(Row) = ResolveRow(Surface) else {
			return Err(format!("Unknown_Surface:{}", Surface));
		};

		return match Row.Body.Provider.as_str() {
			"Native" => Native(Surface, Args),

			"Relay" => {
				match crate::Relay::Handle::Fn(Surface, Args) {
					Some(Result) => Result,

					None => Err(format!("Relay:{}", Surface)),
				}
			},

			"Discard" => Ok(String::new()),

			_ => {
				match crate::Relay::Handle::Fn(Surface, Args) {
					Some(Result) => Result,

					None => Err(format!("Passthrough:{}", Surface)),
				}
			},
		};
	}

	let Outcome =
		crate::Surface::Projection::Contract::Registry::Handle(Surface, Args);

	match Outcome {
		Err(Error) if Error.starts_with("Passthrough:") => {
			match crate::Relay::Handle::Fn(Surface, Args) {
				Some(Result) => Result,

				None => Err(Error),
			}
		},

		Other => Other,
	}
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};
use url::Url;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Environment::LanguageFeatureProvider::Lifecycle,
	dev_log,
};
use super::{
	super::Resolution::ResolveRow::Fn as ResolveRow,
	Native::Fn as Native,
};
use self::Fn as Handle;
