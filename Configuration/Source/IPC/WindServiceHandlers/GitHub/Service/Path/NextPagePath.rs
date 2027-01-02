//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Path::NextPagePath: resolve the API-relative next page path from a Link header

/// Resolves the API-relative next page path from a Link header.
pub(in crate::IPC::WindServiceHandlers::GitHub::Service) fn Fn(
	ApiBase: &str,

	_ResponseUrl: &str,

	Link: Option<&str>,
) -> Option<Option<String>> {
	let Link = Link?;

	let Some(Next) = NextLinkOf::Fn(Link) else {
		return match Link.to_ascii_lowercase().contains("next") {
			true => Some(None),

			false => None,
		};
	};

	let Base = Url::parse(ApiBase).ok()?;

	let Target = Url::parse(&Next).or_else(|_| Base.join(&Next)).ok()?;

	let Prefix = format!("{}/", Base.path().trim_end_matches('/'));

	let Escapes = Target.scheme() != Base.scheme()
		|| Target.host_str() != Base.host_str()
		|| Target.port_or_known_default() != Base.port_or_known_default()
		|| !Target.path().starts_with(&Prefix)
		|| !Target.username().is_empty()
		|| Target.password().is_some()
		|| Target.fragment().is_some()
		|| PathUnsafe::Fn(&Next);

	if Escapes {
		return Some(None);
	}

	let Tail = &Target.path()[Prefix.len()..];

	let Query =
		Target.query().map(|Each| format!("?{Each}")).unwrap_or_default();

	Some(Some(format!("/{Tail}{Query}")))
}

use url::Url;

use super::{NextLinkOf, PathUnsafe};
