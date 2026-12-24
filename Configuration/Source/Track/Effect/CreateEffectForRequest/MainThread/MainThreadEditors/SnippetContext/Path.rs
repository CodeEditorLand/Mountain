//! # CreateEffectForRequest::MainThread::Families::MainThreadEditors::SnippetContext::Path: URI path portion

use super::Struct;

impl Struct {
	/// The path portion of the URI, without a leading `file://`.
	pub(crate) fn Path(&self) -> String {
		self.URI.strip_prefix("file://").unwrap_or(&self.URI).replace('\\', "/")
	}
}
