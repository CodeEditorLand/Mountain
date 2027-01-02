//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Path::ReadUrl: resolve one REST read URL, refusing a path that escapes the API endpoint

/// Resolves one REST read URL, refusing a path that escapes the API endpoint.
pub(in crate::IPC::WindServiceHandlers::GitHub::Service) fn Fn(ApiBase: &str, Path: &str) -> Result<String, &'static str> {
	if !Path.starts_with('/') || Path.starts_with("//") || PathUnsafe::Fn(Path) {
		return Err("GitHub reads require an API-relative path");
	}

	let Base =
		Url::parse(ApiBase).map_err(|_| "Invalid GitHub read API endpoint")?;

	let Joined = Url::parse(&format!("{ApiBase}{Path}"))
		.map_err(|_| "GitHub reads require an API-relative path")?;

	if Joined.scheme() != Base.scheme()
		|| Joined.host_str() != Base.host_str()
		|| Joined.port_or_known_default() != Base.port_or_known_default()
	{
		return Err("GitHub read escaped its API endpoint");
	}

	let Prefix = format!("{}/", Base.path().trim_end_matches('/'));

	if !Joined.path().starts_with(&Prefix)
		|| !Joined.username().is_empty()
		|| Joined.password().is_some()
		|| Joined.fragment().is_some()
	{
		return Err("GitHub read escaped its API endpoint");
	}

	Ok(Joined.to_string())
}

use url::Url;

use super::PathUnsafe;
