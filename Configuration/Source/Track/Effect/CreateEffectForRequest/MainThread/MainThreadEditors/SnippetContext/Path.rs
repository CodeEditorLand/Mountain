//! # CreateEffectForRequest::MainThread::Families::MainThreadEditors::SnippetContext::Path: URI path portion

impl MainThreadEditorsSnippetContext {
	/// The path portion of the URI, without a leading `file://`.
	pub(crate) fn Path(&self) -> String {
		Spatial::Path::Slash::Fn(
			self.URI.strip_prefix("file://").unwrap_or(&self.URI),
		)
	}
}

use super::MainThreadEditorsSnippetContext;
