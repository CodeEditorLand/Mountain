//! # CreateEffectForRequest::MainThread::Families::MainThreadEditors::SnippetContext::FileName: last path segment

impl Struct {
	/// The last path segment.
	pub(crate) fn FileName(&self) -> String {
		let Path = self.Path();

		Path.rsplit('/').next().unwrap_or("").to_string()
	}
}

use super::Struct;
