//! # CreateEffectForRequest::FileWatcher::Path::PathOfURI: URI path extractor

/// Extracts the path component of a URI string (or returns the text itself
/// when it carries no `scheme://authority`).
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Files::FileWatcher) fn Fn(
	Text: &str,
) -> String {
	match Text.find("://") {
		Some(Index) => {
			let AfterAuthority = &Text[Index + 3..];

			match AfterAuthority.find('/') {
				Some(Slash) => AfterAuthority[Slash..].to_string(),

				None => "/".to_string(),
			}
		},

		None => Text.to_string(),
	}
}
