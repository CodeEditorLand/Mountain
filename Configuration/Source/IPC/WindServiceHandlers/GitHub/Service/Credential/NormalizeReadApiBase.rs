//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Credential::NormalizeReadApiBase: normalize one trusted HTTPS API base URI

/// Normalizes one trusted HTTPS API base URI (no credentials, query or
/// fragment).
pub(in crate::IPC::WindServiceHandlers::GitHub::Service) fn Fn(Text: &str) -> Result<String, GatewayError> {
	let Invalid = || {
		GatewayError {
			Message: String::from("Invalid GitHub read API endpoint"),

			Kind: "validation",
		}
	};

	let Parsed = Url::parse(Text).map_err(|_| Invalid())?;

	if Parsed.scheme() != "https"
		|| !Parsed.username().is_empty()
		|| Parsed.password().is_some()
		|| Parsed.query().is_some()
		|| Parsed.fragment().is_some()
	{
		return Err(Invalid());
	}

	Ok(Parsed.as_str().trim_end_matches('/').to_string())
}

use url::Url;

use super::GatewayError::Struct as GatewayError;
