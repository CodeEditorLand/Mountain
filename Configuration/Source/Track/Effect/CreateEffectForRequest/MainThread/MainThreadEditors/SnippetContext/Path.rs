//! # CreateEffectForRequest::MainThread::Families::MainThreadEditors::SnippetContext::Path: URI path portion

impl Struct {

	/// The path portion of the URI, without a leading `file://`.
	pub(crate) fn Path(&self) -> String {
		self.URI.strip_prefix("file://").unwrap_or(&self.URI).replace('\\', "/")
	}
}

use super::Struct;
