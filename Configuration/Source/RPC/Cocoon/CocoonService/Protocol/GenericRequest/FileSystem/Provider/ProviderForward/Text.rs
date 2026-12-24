//! # GenericRequest::FileSystem::Provider::ProviderForward::Text: URI/path text reader

use serde_json::Value;

use crate::RPC::CocoonService::Protocol::GenericRequest::Parameters;

/// Reads the URI/path text, preferring the requested extractor.
pub fn Fn(Params:&Value, PreferUri:bool) -> String {
	let (Preferred, Fallback) = match PreferUri {
		true => (Parameters::Uri::Fn(Params), Parameters::Path::Fn(Params)),

		false => (Parameters::Path::Fn(Params), Parameters::Uri::Fn(Params)),
	};

	match Preferred.is_empty() {
		true => Fallback,

		false => Preferred,
	}
}
