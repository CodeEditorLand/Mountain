//! # CreateEffectForRequest::LanguageFeatures::Registration: derived legacy provider registration wires
//!
//! ## Contract
//!
//! - `Const`: the legacy snake-case notification wire table `(wire,
//!   ProviderType::DTOProviderType)` projected from the generated
//!   language-feature surface
//!   (`GeneratedSurface::LanguageFeatureSurface::Const`, written by `Maintain
//!   Codegen LanguageFeatureSurface` from the upstream `VSCodeSchema` /
//!   `VSCodeProtocol` facts, the Common `ProviderType` enum and the owned
//!   legacy wire policy). No wire table is authored here; `Lower::Track` reads
//!   the same generated table.
//! - `Provider(&str) -> Option<ProviderType::DTOProviderType>`: looks up a
//!   legacy snake-case wire in `Const`, then derives a non-language provider
//!   kind from the canonical generated `SurfaceDescriptor` Provider rows
//!   (`Generated_Transport_SurfaceDescriptor::By_Family("
//!   LanguageFeaturesProvider")`): the method token after `register_` and
//!   before an optional `_provider` / `_support` suffix is matched against the
//!   snake-case `ProviderType` variant label. No non-language wire list exists.
//! - `Is_Provider_Wire(&str) -> bool`: whether `Provider` recognizes the
//!   method.
//!
//! ## Limits
//!
//! - The derived `ProviderType` lookup deserializes the matched variant label
//!   through the `ProviderType` wire names (preserving the `UriHandler` /
//!   `ExternalUriOpener` renames); a label with no wire name is not recognized.
//! - Legacy naming exceptions live in the Maintain generator's owned
//!   `LegacyWireAliases` policy rows, not in this module.

pub use crate::GeneratedSurface::LanguageFeatureSurface::Const;

/// The provider kind registered under a legacy provider wire name.
pub fn Provider(MethodName: &str) -> Option<ProviderType::DTOProviderType> {
	if let Some((_, Kind)) = Const.iter().find(|(Wire, _)| *Wire == MethodName)
	{
		return Some(*Kind);
	}

	let Token = MethodName.strip_prefix("register_")?;

	let Token = Token.strip_suffix("_provider").unwrap_or(Token);

	let Token = Token.strip_suffix("_support").unwrap_or(Token);

	for Row in crate::Generated_Transport_SurfaceDescriptor::By_Family(
		"LanguageFeaturesProvider",
	) {
		if Snake_Case(&Row.Body.Member) == Token {
			return Provider_Type_Of(&Row.Body.Member);
		}
	}

	None
}

/// Whether `MethodName` is a recognized provider registration wire.
pub fn Is_Provider_Wire(MethodName: &str) -> bool {
	Provider(MethodName).is_some()
}

fn Provider_Type_Of(Variant: &str) -> Option<ProviderType::DTOProviderType> {
	let Wire = match Variant {
		"URIHandler" => "UriHandler",

		"ExternalURIOpener" => "ExternalUriOpener",

		Other => Other,
	};

	serde_json::from_str::<ProviderType::DTOProviderType>(&format!(
		"\"{Wire}\""
	))
	.ok()
}

/// Snake-case a CamelCase/PascalCase identifier, keeping acronym boundaries
/// (`URIHandler` -> `uri_handler`, `ExternalURIOpener` ->
/// `external_uri_opener`).
fn Snake_Case(Text: &str) -> String {
	let Chars: Vec<char> = Text.chars().collect();

	let mut Out = String::new();

	for (Index, &Character) in Chars.iter().enumerate() {
		if Character.is_ascii_uppercase() {
			let Previous =
				if Index > 0 { Some(Chars[Index - 1]) } else { None };

			let Next = Chars.get(Index + 1).copied();

			let Boundary = match Previous {
				Some(Each)
					if Each.is_ascii_lowercase() || Each.is_ascii_digit() =>
				{
					true
				},

				Some(Each) if Each.is_ascii_uppercase() => {
					matches!(Next, Some(Following) if Following.is_ascii_lowercase())
				},

				_ => false,
			};

			if Boundary && !Out.is_empty() && !Out.ends_with('_') {
				Out.push('_');
			}

			Out.push(Character.to_ascii_lowercase());
		} else {
			Out.push(Character);
		}
	}

	Out
}

use Common::LanguageFeature::DTO::ProviderType;
