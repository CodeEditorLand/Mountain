//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Path::ManualRedirectTarget: resolve one `redirect: 'manual'` Location header against the request URL

/// Resolves one `redirect: 'manual'` Location header against the request URL;
/// a missing header or an invalid target is `malformedResponse`, a non-https or
/// credentialed target is `authorization`.
pub(in crate::IPC::WindServiceHandlers::GitHub::Service) fn Fn(
	Location: Option<&str>,

	RequestUrl: &str,
) -> Result<String, (String, &'static str)> {
	let Some(Location) = Location.filter(|Each| !Each.trim().is_empty()) else {
		return Err((
			String::from("GitHub API redirect was missing a Location header"),
			"malformedResponse",
		));
	};

	let Base = Url::parse(RequestUrl).map_err(|_| {
		(
			String::from("GitHub API redirect used an invalid target"),
			"malformedResponse",
		)
	})?;

	let Target = Url::parse(Location)
		.or_else(|_| Base.join(Location))
		.map_err(|_| {
			(
				String::from("GitHub API redirect used an invalid target"),
				"malformedResponse",
			)
		})?;

	if Target.scheme() != "https"
		|| !Target.username().is_empty()
		|| Target.password().is_some()
	{
		return Err((
			String::from("GitHub API redirect used an unsafe target"),
			"authorization",
		));
	}

	Ok(Target.to_string())
}

use url::Url;
