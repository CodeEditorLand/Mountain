//! # CreateEffectForRequest::MainThread::Families::MainThreadEditors::SnippetContext::FileName: last path segment

impl MainThreadEditorsSnippetContext {

	/// The last path segment.
	pub(crate) fn FileName(&self) -> String {
		self.Path().rsplit('/').next().unwrap_or("").to_string()
	}
}

use super::MainThreadEditorsSnippetContext;
