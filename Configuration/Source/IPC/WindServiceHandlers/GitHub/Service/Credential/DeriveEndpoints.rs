//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Credential::DeriveEndpoints: derive GitHub endpoints for an optional enterprise authorization server

/// Derives the GitHub endpoints for an optional enterprise authorization
/// server.
pub(in crate::IPC::WindServiceHandlers::GitHub::Service) fn Fn(
	AuthorizationServer: Option<&str>,
) -> Result<(String, String, Option<String>), GatewayError> {
	let DotCom = || {
		(
			String::from("https://api.github.com"),
			String::from("https://api.github.com/graphql"),
			Some(String::from("https://raw.githubusercontent.com")),
		)
	};

	let Some(Server) = AuthorizationServer.filter(|Each| !Each.is_empty())
	else {
		return Ok(DotCom());
	};

	let Ok(Parsed) = Url::parse(Server) else {
		return Ok(DotCom());
	};

	let Some(Host) = Parsed.host_str() else {
		return Ok(DotCom());
	};

	if matches!(Host, "github.com" | "www.github.com" | "api.github.com") {
		return Ok(DotCom());
	}

	let Scheme = match Parsed.scheme() {
		"" => "https",

		Other => Other,
	};

	if Host.ends_with(".ghe.com") {
		return Ok((
			format!("{Scheme}://api.{Host}"),
			format!("{Scheme}://api.{Host}/graphql"),
			None,
		));
	}

	Ok((
		format!("{Scheme}://{Host}/api/v3"),
		format!("{Scheme}://{Host}/api/graphql"),
		None,
	))
}

use url::Url;

use super::GatewayError::Struct as GatewayError;
