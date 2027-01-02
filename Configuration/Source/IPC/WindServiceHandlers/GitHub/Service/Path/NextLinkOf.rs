//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Path::NextLinkOf: read `rel="next"` from a Link header value

/// Reads `rel="next"` from a Link header value.
pub(in crate::IPC::WindServiceHandlers::GitHub::Service) fn Fn(Link: &str) -> Option<String> {
	for Part in Link.split(',') {
		let Trimmed = Part.trim();

		let Some(Close) = Trimmed.strip_prefix('<') else {
			continue;
		};

		let Some((Url, Rest)) = Close.split_once('>') else {
			continue;
		};

		let Rel = Rest.split(';').find_map(|Each| {
			let Each = Each.trim();

			let Value = Each.strip_prefix("rel=")?;

			Some(Value.trim_matches('"').trim_matches('\'').to_string())
		});

		let Some(Rel) = Rel else {
			continue;
		};

		if Rel.split_whitespace().any(|Each| Each == "next") {
			return Some(Url.to_string());
		}
	}

	None
}
