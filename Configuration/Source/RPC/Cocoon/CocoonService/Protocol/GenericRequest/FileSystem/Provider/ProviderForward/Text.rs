//! # GenericRequest::FileSystem::Provider::ProviderForward::Text: URI/path text reader

/// Reads the URI/path text, preferring the requested extractor.
pub fn Fn(Params: &Value, PreferURI: bool) -> String {
	let (Preferred, Fallback) = match PreferURI {
		true => (Parameters::URI::Fn(Params), Parameters::Path::Fn(Params)),

		false => (Parameters::Path::Fn(Params), Parameters::URI::Fn(Params)),
	};

	match Preferred.is_empty() {
		true => Fallback,

		false => Preferred,
	}
}

use serde_json::Value;

use crate::RPC::CocoonService::Protocol::GenericRequest::Parameters;
